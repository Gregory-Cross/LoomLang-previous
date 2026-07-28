# Certified edge knowledge and atomic action metrics

## Orthogonal edge knowledge

Track B keeps three edge properties independent:

- `EdgeLegality` states whether the B1 transition relation admits an edge in the current partial state.
- `CertifiedEdgeClass` states deployable proof knowledge: required in every compatible optimum, optional across compatible optima, excluded from every compatible optimum, or unresolved.
- `EdgeTendency` is a metric-derived preference with no authority to remove or force an edge.

There is no undifferentiated "optimal edge" class. Required and optional-optimal support are distinct. Certificate payloads and optimal-completion witnesses are opaque; B1.5a adds verifier interfaces but no deployable certificate constructor.

Every proof fact has an explicit `EdgeFactScope`: instance-global, one stable candidate-state fingerprint, or one stable branch-assumption set. Applicability checking never widens a candidate or branch fact to global scope.

Verified requirement and exclusion tokens can be produced only by an `EdgeCertificateVerifier`. Evaluator truth is not accepted as deployable certificate authority. The initial execution mode remains `EdgePruningMode::None`; B1.5a defines no filtering or forcing path.

## Evaluator-only optimal edge support

The B1.5b evaluator computes exact edge support over every optimal tour. For each complete-graph edge it records one evaluation label: required in every optimum, present in some but not every optimum, or absent from every optimum.

The dynamic program carries both the union and intersection of edge sets across tied optimal paths. It also counts rooted directed tour presentations so the audit can distinguish one undirected optimum from multiple undirected optima. The aggregate report accounts for every edge of every discovery instance and records exact oracle work.

These labels are evaluation truth, not deployable certificates. They live outside `loomlab::atomic_metric`; they cannot enter `DecisionContext`, action observations, ranker caches, legality, or transitions. The audit loads only the discovery partition through the existing induction-access boundary. It never constructs an edge requirement or exclusion certificate.

## Exact action metric contracts

Track B action metrics use Rust-typed kernels with Loom-level semantic schema identities. The contract introduces no Loom `TypeId` or conventional type ontology. Every definition records a stable semantic schema, acquisition scope, deployability, fidelity, executable-kernel identity, and evidence identity.

Observations use exact ordered codomains: Boolean, unsigned integer, signed integer, exact unsigned pair, or a tie-preserving rank triple. Each observation records its metric, value, source artifact, stable state, admissible action, and exact work receipt. Floating point, approximate normalization, ratios, coefficients, and scalar mixtures are absent.

Metric acquisition is transactional. `quote()` reads context and cache state without mutation. The executor reserves the complete action-set quote before invoking a kernel. Computation produces an unpublished immutable candidate bundle; actual work must exactly match the quote. Cache insertion and observation publication happen only after complete bundle validation and successful ranking. Budget failure or work-contract failure publishes neither observations nor cache state.

## Exact symmetric-distance metrics

The B2a source is the lossless exact `SymmetricDistanceMatrix`. Five per-action metrics are admitted:

- candidate edge weight;
- tie-preserving weight rank across the complete admissible set;
- exact gap from the minimum admissible weight;
- exact incident-weight rank at the canonical left endpoint; and
- exact incident-weight rank at the canonical right endpoint.

All ranks preserve tied action tiers. Metric computation canonicalizes action order, so permuting the supplied admissible slice does not change observations. Canonical edge order remains solely the executor's final tie-break.

`SingleMetricRanker` exists only under test configuration to validate one kernel at a time. It is not a named TSP procedure, deployable policy, catalog entry, or policy-enumeration mechanism.

## Exact partial-tour state metrics

The B2b source is the exact current `PartialTourForest` and canonical component partition. The action-varying observations are the canonical endpoint-degree pair before transition, total endpoint degree slack after transition, smaller and larger endpoint-component sizes, merged size after transition, component-size imbalance, and exact final-cycle-closure Boolean.

Kernels read but never mutate `PartialTourState`. Endpoint presentation order cannot change an observation. State fingerprints, degrees, components, selected edges, and accumulated cost are revalidated before quoting or execution; a forged fingerprint or inconsistent state fails before a kernel runs.

`component_count_after` is intentionally absent because it is constant across ordinary admissible inter-component actions. Continuation count is also absent: it is a future expensive metric requiring a hypothetical transition and complete admissibility recomputation for every action.

## Exact selected-MST metrics

B2c admits one `DeterministicSelectedMinimumSpanningTree` artifact for an executor instance. Its provenance identifies the artifact content, construction algorithm, and tie-break rule. The current deterministic Prim construction is explicitly `DeterministicRepresentativeDependent`: observations describe that selected tree and are not claimed invariant across every MST or city relabeling. An isomorphism-invariant claim must pass a separate equivariance audit.

Construction validates the tree against the source matrix, checks connectivity and acyclicity, verifies the total weight, and checks the MST cycle property. It then builds exact all-pairs tables for path weight, hop count, maximum path-edge weight, and selected-edge membership. This construction work is charged once as per-instance representation work; action kernels perform exact table lookups.

The five selected-representative metrics are:

- whether the candidate is an edge of the selected MST;
- selected-MST path hop count;
- selected-MST path weight;
- maximum selected-MST edge weight on the endpoint path; and
- replacement slack, defined as candidate weight minus the maximum edge weight on that path.

Replacement slack must be nonnegative for every complete-graph edge. A negative result is an executable minimum-property violation, not a signed observation. Selected-MST metric acquisition requires a matching admitted artifact, incorporates its fingerprint into the cache identity, and fails closed on missing or foreign artifacts.

## Independent metric-kernel audit

The review-gate evaluator reports every B2 metric independently. It records exact observation coverage, missing values, distinct values, quote and actual work, selected-MST representation-construction work and representative dependence, cache hits and misses, and unique versus tied top tiers. Audit orientations are descriptive single-metric configurations, not deployable policies or a policy grammar.

Evaluator-only optimal-edge labels add descriptive alignment counts: required edges in the top tier, excluded edges in the bottom tier, pairwise ordering across required/optional/excluded support, and instances where a metric makes no distinction. Oracle labels never enter an execution context, metric definition, observation, source artifact, cache key, or ranker. This is descriptive alignment, not causal utility.

## Dynamic decision-state metric audit

### Canonical semantic state identity

B2.5 distinguishes mathematical state identity from replay diagnostics. `SemanticStateFingerprint` hashes a versioned, domain-separated serialization of the executor-instance identity and sorted selected-edge set. It excludes transition order, step number, work, cache contents, metric observations, ranker identity, and tie-break history. This semantic identity is authoritative for cross-intervention state matching and metric-cache identity.

The existing full derived-state fingerprint remains an integrity snapshot over degrees, canonical components, accumulated cost, and selected edges. `ExecutionSnapshotFingerprint` may additionally bind a semantic state to deterministic work and a trace prefix; it is never used for semantic reconvergence. Exhaustive small-state checks require every legally commuting transition order that reaches one selected-edge set to produce equal degrees, components, cost, and semantic identity.

### Live single-metric trajectories

B2.5a runs the unchanged width-one executor with `SearchMode::SingleTrajectory` and `EdgePruningMode::None`. Each intervention contains exactly one exact metric in each meaningful orientation; Boolean observations use prefer-true/prefer-false and all other exact codomains use minimize/maximize. A separate all-tied intervention supplies the mechanical canonical control. These interventions are evaluator configurations, not policies, and no grammar, threshold, ratio, coefficient, combination, geometry, pruning, or candidate frontier exists.

Every successful decision records its semantic state, complete admissible edge set, observation-bundle fingerprint, complete ordered tiers, selected edge, exact quoted and actual metric work, cache telemetry, and replayable transition delta. The executor alone performs canonical tie-breaking. Metric bundles are published transactionally, and a failed decision produces no dynamic trace entry. Cache-enabled and cache-disabled runs must have identical semantic traces; action input permutation cannot alter tiers.

The discovery runner uses only the existing induction access boundary. It executes all 34 meaningful single-metric orientations plus the all-tied reference on discovery instances and cannot request adversarial or sealed corpus data.

### Offline dynamic optimal support

B2.5b replays a completed metric trajectory through an evaluator-only `OptimalCompletionEvaluator`. The interface defines exact optimum cost, surviving-optimum counts, and action classification without requiring the executor to materialize every optimal tour. The bounded pilot implementation enumerates a canonical optimal-tour family behind that interface; a constrained exact solver or compressed family may replace it without changing the audit contract. No evaluator object, support label, or oracle-derived cache entry is reachable from action generation, metric acquisition, ranking, or transition application.

Support is conditional on the exact partial state. An action is required when every globally optimal tour still compatible with that state contains it, optional when compatible optima exist both with and without it, absent when compatible optima exist but none contains it, and `NoGlobalOptimumRemaining` only after an earlier transition destroyed all global support. Replay records the first irreversible divergence and stops assigning invented support credit after that point.

### State-matched null and budget censoring

The decision-local null is evaluated from the same `SemanticStateFingerprint`, admissible action set, and surviving-optimum family as the metric intervention. It replaces the semantic preorder with one flat tier and lets the executor's canonical ordering choose. The report distinguishes metric-only preservation, null-only preservation, joint preservation, joint failure, and complete top- and bottom-tier support composition. The standalone all-tied trajectory remains a whole-run control, but decisions at equal numeric depths on different states are never treated as counterfactuals.

Trajectory termination is orthogonal to semantic divergence. Budget exhaustion commits no partial decision, computes no final regret, and is recorded as `NotObservedBeforeTermination` when every completed prefix transition preserved a global optimum. Valid prefix decisions remain available for depth-conditioned reporting with explicit at-risk and censored denominators. Incomplete trajectories never enter completed-tour regret aggregates.

### Dynamic complementarity and review gate

B2.5c aggregates only discovery trajectories by intervention, instance family, city count, and decision depth. It reports flat and discriminative decisions, complete-tier breadth, state-conditional support alignment, exact normalized regret, worst-case regret, deterministic work, cache use, and mechanical tie reliance without collapsing them into a weighted score. The Pareto report keeps regret, worst-case regret, work, and ties as separate axes.

Ranking-equivalence classes require identical semantic-state domains and identical ordered tiers on every compared state. Pairwise complementarity is computed only on intersections of `(problem, SemanticStateFingerprint)` keys. Equal decision depths reached through different selected-edge sets are never compared. The readiness disposition is a descriptive review result: repeated complementarity requires each member of at least one metric pair to uniquely expose support-preserving top-tier actions on two or more shared states. This fixed review threshold is not a policy parameter and creates no deployable learner.

The report is generated through the induction-only corpus API, contains the discovery corpus identity, executes the all-tied control and all 34 exact single-metric orientations, and is hashed after deterministic canonical serialization. Adversarial and sealed instances remain inaccessible. B2.5 ends at this report; it defines no policy grammar, metric combination, threshold, geometry, pruning rule, or multiple-candidate search.

## Bounded exact metric policies

### Grammar and identity

B3 admits exactly `AllTied`, one exact `MetricTerm`, or one ordered `Lexicographic2` pair of distinct terms. A term is a registered metric identity plus minimize/maximize direction; Boolean prefer-false/prefer-true behavior is the corresponding exact ordering. The registry currently contains 17 metrics and therefore 34 legal directional terms. The complete grammar is consequently 1 all-tied control, 34 singles, and 34 × 33 ordered pairs: 1,157 candidates. All-tied is not a metric term and cannot appear inside a pair.

Policy fingerprints bind the grammar variant, exact metric identities, directions, and term order. No policy can inspect family, size, partition, oracle support, optimal cost, named Track A results, or previous experimental outcomes. B3 contains no threshold, conditional, ratio, coefficient, normalization, third term, geometry case, pruning decision, or branching search.

### Staged transactional acquisition

Single policies acquire one exact immutable bundle over the complete admissible action set. A pair first quotes, reserves, and transactionally computes its primary metric over every admissible action. If the primary top tier is a singleton, the secondary is not acquired. Otherwise the secondary is quoted and reserved only over that top tier, then refines it exactly. Lower primary tiers remain ordered only by the primary metric, so the recorded result is explicitly a selection-equivalent preorder rather than a falsely complete secondary ordering.

Each stage has exact quote/actual parity. Failure to reserve the secondary leaves the partial-tour state and decision trace unchanged, publishes no observation bundle, and commits no cache mutation. Primary work already executed remains charged. Reversing the terms preserves the canonical possible metric and representation dependency set but may change actual work, cache behavior, and the selected trajectory.

### Stratified discovery folds

B3 derives four folds solely from the structural-v2 discovery corpus. Within each `(family, city_count)` cell, the eight stable problem fingerprints are sorted and assigned by index modulo four. Each fold therefore contains exactly two instances from each of 25 cells, for 50 instances total. The versioned manifest binds the discovery corpus hash, assignment algorithm identity, every problem assignment, four fold hashes, and a manifest hash. Regeneration must be byte-identical.

The B3 loader rejects every profile other than structural-v2 discovery. The adversarial and sealed partitions remain inaccessible through the induction API. Fold construction does not inspect metrics, tour outcomes, oracle costs, or policy behavior.

### Exhaustive fold evaluation

Every legal policy is executed with `SingleTrajectory` and `EdgePruningMode::None` on all 200 discovery instances. The experiment runner may physically reuse one immutable selected-MST artifact and one offline optimal-completion evaluator per instance, but each policy is charged the representation work it would require independently. Oracle evaluation begins only after executor completion and is unreachable from metric acquisition and ranking.

Every decision trace is replayed. Its policy records must match the semantic state, exact staged acquisition quote, selected top tier, primary and optional secondary bundle fingerprints, and cache receipts. Fold and aggregate results preserve exact-optimal completion counts, exact normalized regret, maximum regret, deterministic work, cache behavior, tie reliance, termination counts, and state-matched null differentials. Invariant failure or emergency timeout makes the evaluation fail closed; atomic budget exhaustion and dead-end termination remain explicitly reportable outcomes.

### Pareto and fold-robust frontiers

B3 never collapses quality and physical cost into a weighted score. Aggregate dominance compares exact-optimal completions, summed exact normalized regret, maximum regret, deterministic work, and canonical tie reliance independently. The exploratory frontier contains every aggregate non-dominated candidate.

The frozen robust frontier adds a leave-one-fold-out firewall. For each held-out fold, the comparison single metric is selected using only the other three folds. A frozen candidate must be aggregate non-dominated and must not be strictly dominated on any held-out fold by either all-tied or that training-selected single. Quality-first, work-first, and low-tie-reliance profiles are deterministic named views over this frontier, not new scalar objectives. No more than four distinct frozen candidates advance to review.

Observed B2.5 ranking equivalence may group reported single policies, but it cannot prune ordered pair terms. Only identical action-tier traces on identical observed states are claimed, never universal metric equivalence.

### Replayable policy certificates

Every evaluated candidate has a certificate binding its grammar and ordered term identity, metric registry, discovery corpus, fold manifest, executor semantics, work contract, four exact fold results, and independently reaggregated result. The checker reconstructs fold and aggregate results from per-instance run hashes, verifies fold membership, recomputes policy and certificate identities, and independently validates all Pareto and robust-frontier claims.

Metric-identity, term-order, fold-assignment, aggregate-result, certificate-hash, and frontier tampering fail closed. A separate reexecution verifier reruns a certified policy through the discovery-only executor and trace validator. The complete report is deterministically serialized and hashed; regenerating it must be byte-identical. B3 stops at the frozen discovery frontier and performs no CatGraph lowering or access to adversarial or sealed outcomes.

## B3.5 symmetry and selected-MST representative audit

### Canonical endpoint orientation

Symmetric TSP edges are mathematically unoriented. `CanonicalEdgeId` orders endpoints only for serialization, so endpoint U and endpoint V have `CanonicalSerializationOnly` orientation. B3.5 evaluates the U-incident and V-incident rank observations on every admissible edge along the frozen pair's discovery trajectories. Any changed observation under exchanging these nonsemantic roles rejects an endpoint-asymmetric policy as a deployable structural policy.

### Layered relabeling audit

For every discovery instance, B3.5 constructs identity, reversal, cyclic-rotation, stable-fingerprint, and fixed-derangement permutations. Each distance matrix is rebuilt from the raw permuted instance and verified pointwise as an isomorphism. The deterministic selected MST is then recomputed rather than copied from the original.

The audit separately records exact selected-representative matches, equivalent minimum-weight representative changes, raw metric-value and state-matched preorder equivariance, canonical final tie-break sensitivity, and execution equivariance defects. Post-divergence states are never attributed to metric sensitivity. The three frozen policies are all-tied, minimum replacement slack, and minimum replacement slack followed by endpoint-V incident rank. No policy search occurs.

### Exact MST ambiguity severity

MST uniqueness is witnessed by strictly positive replacement slack for every non-tree edge; zero slack provides an exact non-uniqueness witness. Every zero-slack one-edge exchange records its removable path-maximum edge, affected vertices, and exact degree, leaf-count, and diameter changes.

For every instance, B3.5 also solves a lexicographic graphic-matroid objective: first minimize original tree weight, then minimize retained canonical-MST edges. A checked composite `i128` weight with a dominating factor greater than the tree size constructs a minimum-weight witness with maximum edge-set divergence from the selected tree. Degree, leaf, and diameter values describe that witness only; they are not claimed globally maximal.

### Executable gate result

The discovery-only report found endpoint-role asymmetry on 21,514 of 26,161 observations and on all 200 instances. The best aggregate pair exhibited state-matched semantic metric sensitivity in 700 of 1,000 relabeling cases. Of the 200 selected MSTs, 167 were unique and 33 non-unique; reconstructed relabelings changed the selected representative in 83 of 1,000 instance-relabeling cases, with maximum edge symmetric difference eight.

Therefore B3.5 records `RejectedEndpointSerializationSensitivity`. The nine-completion B3 gain remains an experimental artifact finding, but the pair is not deployable. The gate explicitly leaves B3.5b continuation analysis and B3.5c replication unauthorized. No replication corpus is preregistered, and adversarial and sealed partitions remain unread. The next reviewable work is a B2d checkpoint defining endpoint-symmetric observations; B3.5 itself adds no replacement metric, conditional, pruning rule, or candidate frontier.

## Executable action-metric symmetry contracts

B2d makes symmetry and representation dependence part of each metric's registered semantic contract. An undirected endpoint metric may be deployable only when its exact observations are invariant under swapping the endpoints and equivariant under city relabeling. A metric may instead declare genuine directed-edge equivariance, or declare that it intentionally depends on canonical serialization. The latter classification is research-only and cannot enter newly enumerated deployable policies.

The historical endpoint-U and endpoint-V incident-rank identities and comparison semantics remain unchanged for certificate replay. Their contracts now say `CanonicalSerializationDependent` and `ResearchOnly`. All selected-MST metrics separately declare dependence on the deterministic selected representative; endpoint symmetry never erases that representation qualification.

Exact endpoint-rank repair uses a normalized rational interval recording the fraction of incident actions strictly better and the fraction no worse. Ordering first compares the exact lower endpoints and then exact upper endpoints by widened integer cross-products. No floating-point rank normalization enters values, comparisons, identities, or reports.

### Minimal endpoint-symmetric basis

The repaired basis contains exactly four new metrics: best and worst endpoint incident-rank intervals, plus best and worst endpoint incident excess. Minimum and maximum summarize the unordered endpoint pair without inventing an orientation, sum, ratio, coefficient, or normalization.

Rank acquisition scans the admissible frontier once per candidate to construct both endpoint intervals, then shares that orientation-neutral result between the best and worst observations. Excess acquisition constructs one immutable `EndpointIncidentSummary` per semantic state with a single frontier pass and two endpoint-minimum updates per edge. Both excess metrics use constant-time lookups into that summary. Shared construction work is charged once, per-action lookups are charged exactly, and cache publication remains transactional.

The new observations depend only on the exact distance matrix, partial-tour state, and complete certified admissible frontier. Their result values contain no city identities. Missing endpoint minima for an admissible action, a zero rank denominator, arithmetic overflow, or quote/actual mismatch is an invariant failure rather than an approximate observation.

### B2d symmetry and live-trajectory audit

The B2d report regenerates the frozen B3.5 semantic-state corpus from discovery data: 1,600 states and 26,161 admissible-edge observations across all 200 instances. Each repaired metric is checked on every state under endpoint exchange, five deterministic city relabelings, disabled cache, cold transactional cache, and equivalent warm cache. Relabeled states are constructed from permuted raw distance matrices and mapped partial-tour edges. The offline optimal-completion evaluator is constructed only after live execution and is absent from metric definitions, contexts, observations, and caches.

All four repaired metrics recorded zero endpoint-swap, exact-value relabeling, preorder relabeling, and cache-equivalence failures. The historical endpoint-V metric remained an expected negative control, producing 46,866 exact-value failures and 5,227 preorder failures. Every repaired single-metric trajectory completed under its deterministic budget without invariant failure.

The complete single-metric results, in best-rank, worst-rank, best-excess, worst-excess order, produced 97, 111, 88, and 108 exact tours out of 200. These are descriptive interventions, not selected policies. Their exact work, regret, top-tier, cache, and state-matched null differentials remain separate report dimensions.

### Replacement-slack tie refinement

B2d evaluates repaired metrics offline only within ambiguous top tiers from the frozen minimum selected-MST replacement-slack trajectory. It does not promote, execute, or fingerprint a lexicographic pair. Across 1,600 primary decisions, replacement slack left 1,095 ambiguous top tiers containing 5,436 actions.

Worst endpoint incident rank was the strongest lawful refiner: it reduced those tiers to 1,902 actions, changed 674 mechanical choices, rescued 47 still-live optima, harmed 25, and had positive net rescue in all four discovery folds. Best endpoint rank recorded 28 rescues and 12 harms, also positive in all four folds. Best excess was net harmful; worst excess was mixed across folds.

The tie-ceiling report makes no automorphism claim. Of 1,095 ambiguous primary sets, at least one repaired metric produced a singleton for 679 and a strict but still-tied refinement for 383. Only 33 were equal under the complete current B2d basis; these are `CurrentMetricBasisIndistinguishable` and `UnresolvedInvariantTie`, not structurally indistinguishable. `CertifiedAutomorphic` remains zero because B2d adds no automorphism subsystem.

The executable review disposition is `SymmetricMetricUsefulAndStable`, corresponding to B2d Outcome A. This authorizes review of a future sanitized B3 rerun, but B2d itself promotes no pair, reads no adversarial or sealed instance, and adds no conditional, threshold, pruning rule, geometry, or multi-trajectory execution.

## B3r deterministic evaluation and certificate boundary

B3r admits only deployable metric terms and evaluates each policy-instance
trajectory in a cold, policy-local acquisition session. Physical workers perform
only indexed policy mapping. A single evaluation-local pool is reused across the
discovery run; complete instance batches are reassembled in policy order before
all checked aggregation, Pareto construction, baseline selection, certificate
assembly, and serialization on the coordinator thread.

Certified evaluation rejects wall-clock budgets. Worker count and schedule
version are execution provenance only: they do not enter policy identity,
deterministic work, Pareto coordinates, or the semantic report hash. Serial,
two-worker, and pinned-worker fixtures must produce identical semantic runs,
trace hashes, acquisition evidence, aggregates, and certificates.

B3r v2 run, fold, aggregate, evaluation-certificate, and report hashes have
distinct domains. Canonical writers bind every serialized scientific field,
presence and enum tags, acquisition scopes, and length-prefixed sequences.
Run evidence includes the cold cache namespace and complete staged acquisition
records, allowing independent reaggregation to reject any field tampering.
Rational-like B3r values are reduced at construction and use an explicit
`NoObservations` variant; historical B3/B3.5/B2d aggregate encodings remain
unchanged.

### Resumable evidence bundle v2

The exhaustive B3r result is a directory of immutable, canonical evidence
rather than one all-or-nothing JSON document. An experiment manifest binds the
unchanged grammar, deployable registry and contracts, discovery corpus and
folds, quality profile, executor and work semantics, and the complete ordered
instance and policy identities. Physical worker, host, time, memory, and resume
data are recorded per attempt outside that semantic identity.

One OS-backed writer lock admits exactly one publishing process. The coordinator
evaluates one complete instance-by-policy batch, validates and orders it, writes
a same-directory temporary shard with `create_new`, flushes and synchronizes it,
reopens and independently verifies it, and finally renames it to an immutable
ledger. Missing shards may be recomputed. Invalid published shards, duplicate
ordinals, stale experiment identities, and non-contiguous shard sequences fail
closed. A restart reconstructs compact checked accumulators by streaming the
contiguous verified prefix, so a crash loses at most the active instance batch.

After all instance ledgers verify, the coordinator reconstructs fold and global
aggregates, QualityFirstV1 held-out baselines, and both Pareto frontiers. Required
relabeling audits are published as independently resumable per-policy ledgers.
The checker distrusts the summary and certificates: it streams the run ledgers
in canonical order and recomputes every aggregate, baseline, frontier,
certificate, audit root, and semantic bundle root. `complete-manifest.json` is
published last and is the sole accepted-result marker; an incomplete directory
is resumable evidence only.
