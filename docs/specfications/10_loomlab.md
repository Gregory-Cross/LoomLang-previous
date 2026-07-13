// docs\specifications\10_loomlab.md
> LoomLab is the algorithmic discovery engine. This spec covers the core AIT framework, Controller, ViewCoordinator, Exsolvent number system, and Scientist sidecar.

---

## Navigation

**Previous:** [SRE](09_sre.md)
**Up:** [README](README.md)

---

**Supersedes:** AUTOMATED_MATHEMATICAL_REASONING_SPEC.md, INFORMATION_THEORETIC_REASONING_SPEC.md

## Abstract

LoomLab is an automated mathematical reasoning system grounded in Algorithmic Information Theory (AIT) and Category Theory. It transforms the Loom compiler into a **Complexity Observatory**—a system that perceives problem structure through information-theoretic lenses and derives algorithms from structural necessity.

**Core Principles:**
1. Problems are information; representations transform accessibility
2. The Loom compiler IS the Kolmogorov compressor
3. Structure-solution mappings are categorical (often adjunctions)
4. Analysis depth is Controller-managed, not fixed
5. **(Phase 33)** Credit attribution flows through the PCG topology, not statistical inference

## 1. Foundational Framework

### 1.1 The Information-Theoretic View

Every problem instance carries information about its solution. The question is: how do we access that information?

```
Instance Information:
┌─────────────────────────────────────────────────────────────┐
│ Explicit: The data given (distances, edges, constraints)    │
│ Latent: Computable from data (MST, spectrum, decomposition) │
│ Hidden: Requires solving (optimal solution)                 │
└─────────────────────────────────────────────────────────────┘

Goal: Make latent information explicit, reducing gap to hidden.
```

### 1.2 Kolmogorov Complexity via Compilation

**The Key Insight:** The Loom compiler IS the Kolmogorov compressor.

```
K(I) ≈ |compile(I)|
```

- If `loomc` compiles instance I into short program P, then K(I) is low
- E-Graph saturation searches for minimal representation
- Best representation = shortest compiled form

### 1.3 The Structure Function

Kolmogorov's Structure Function h(x) measures the "depth" of structure:

```
h(x) = min_S { log|S| : x ∈ S, K(S) + log|S| ≈ K(x) }
```

**Interpretation:**
- **Low h(x):** Object is mostly random noise around simple structure S
- **High h(x):** Object has deep, irreducible algorithmic structure

**Application:** Use h(PCG) to decide WHERE to focus optimization effort.

### 1.4 Categorical Structure

Problems often exhibit adjunction structure:

```
Solve: Inst → Sol    (left adjoint)
U: Sol → Inst        (forgetful functor)

Solve ⊣ U
```

**Why This Matters:** Left adjoints preserve colimits (gluing).
- Decompose instance into parts
- Solve each part
- Glue solutions together
- Divide-and-conquer emerges from categorical necessity

## 2. Controller-Managed Analysis Modes

### 2.1 The Analysis Spectrum

The Controller manages a spectrum of analysis depth:

```
┌─────────────────────────────────────────────────────────────────────────┐
│                     ANALYSIS DEPTH SPECTRUM                             │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                         │
│  LIGHTWEIGHT (Default)                                                  │
│  ├── Surface metrics (size, degree, basic properties)                   │
│  ├── Pattern matching (known structure detection)                       │
│  └── Heuristic salience (from historical data)                          │
│                                                                         │
│  MODERATE (Engage on promising targets)                                 │
│  ├── Compression-based K(I) approximation                               │
│  ├── Symmetry group computation                                         │
│  └── Decomposition analysis (components, separators)                    │
│                                                                         │
│  DEEP (Engage when stuck or high-value)                                 │
│  ├── Structure function h(x) computation                                │
│  ├── Adjunction detection (colimit preservation check)                  │
│  ├── Program inversion (run E-Graph backward)                           │
│  └── Formal concept lattice construction                                │
│                                                                         │
│  EXHAUSTIVE (Rarely, for critical insights)                             │
│  ├── Full algorithmic sufficient statistic search                       │
│  ├── Complete enrichment space exploration                              │
│  └── Cross-domain transfer analysis                                     │
│                                                                         │
└─────────────────────────────────────────────────────────────────────────┘
```

### 2.2 Controller Engagement Decisions

The Controller decides analysis depth based on:

```rust
enum AnalysisMode {
    Lightweight,   // Default: cheap, broad
    Moderate,      // Engage on promising targets
    Deep,          // Engage when stuck or high-value identified
    Exhaustive,    // Rarely, for breakthrough attempts
}

struct EngagementDecision {
    mode: AnalysisMode,
    reason: EngagementReason,
    budget: ComputeBudget,
}

enum EngagementReason {
    // Upgrade triggers
    PromisingTarget { salience_estimate: f64 },
    StuckInExploration { iterations_without_progress: usize },
    HighValueOpportunity { potential_gain: f64 },

    // Downgrade triggers
    DiminishingReturns { recent_gain: f64 },
    BudgetExhausted,
    SufficientProgress,
}
```

### 2.3 Adaptive Engagement Protocol

```
Controller Engagement Protocol:

1. START in Lightweight mode
   - Run cheap heuristics on all targets
   - Estimate salience from historical patterns
   - Identify promising candidates

2. ENGAGE Moderate on promising targets
   - Compute K(I) via compilation
   - Detect symmetries and decomposition
   - Refine salience estimates

3. ENGAGE Deep when:
   - Stuck: No progress for N iterations
   - High-value: Salience estimate > threshold
   - Anomaly: Results contradict expectations

4. RELAX back to Lightweight when:
   - Deep analysis yields diminishing returns
   - Budget exhausted for current target
   - Sufficient insight obtained

5. ENGAGE Exhaustive only when:
   - Explicit user request
   - Potential breakthrough detected
   - Cross-domain transfer opportunity
```

### 2.4 Structure Function as Optional Refinement

Bertram's key insight: Use h(PCG) to filter expensive analysis.

```rust
impl Controller {
    /// Decide whether to engage structure function analysis
    fn should_engage_structure_analysis(&self, pcg: &PCG) -> bool {
        // Only engage if:
        // 1. We're in Deep mode
        // 2. Initial metrics suggest non-trivial structure
        // 3. Budget allows

        if self.mode < AnalysisMode::Deep {
            return false;
        }

        let k_approx = kolmogorov_approx(pcg);
        let size = pcg.node_count();

        // If compression ratio suggests structure worth analyzing
        k_approx < 0.7 && size > MIN_INTERESTING_SIZE
    }

    /// Compute structure function and use it to guide focus
    fn apply_structure_function_filter(&mut self, targets: &[PCG]) -> Vec<PCG> {
        targets.iter()
            .filter(|pcg| {
                let h = structure_function_approx(pcg);
                // High structure function = deep algorithmic content
                // Worth sending to expensive Abductive Engine
                h > STRUCTURE_THRESHOLD
            })
            .cloned()
            .collect()
    }
}
```

## 3. System Architecture

### 3.1 Layer Overview

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                        LOOMLAB ARCHITECTURE                                 │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌───────────────────────────────────────────────────────────────────────┐ │
│  │                    CONTROLLER (Orchestration Layer)                   │ │
│  │                                                                       │ │
│  │  Manages: Analysis mode, engagement decisions, budget allocation      │ │
│  │  Adapts: Based on results, can engage/relax analysis depth            │ │
│  │  Tracks: Progress, stuck detection, opportunity identification        │ │
│  └───────────────────────────────────────────────────────────────────────┘ │
│                                    │                                        │
│              ┌─────────────────────┼─────────────────────┐                  │
│              ▼                     ▼                     ▼                  │
│  ┌─────────────────┐   ┌─────────────────┐   ┌─────────────────┐           │
│  │   LIGHTWEIGHT   │   │    MODERATE     │   │      DEEP       │           │
│  │    ANALYSIS     │   │    ANALYSIS     │   │    ANALYSIS     │           │
│  │                 │   │                 │   │                 │           │
│  │ • Surface       │   │ • K(I) approx   │   │ • Structure h(x)│           │
│  │   metrics       │   │ • Symmetry      │   │ • Adjunction    │           │
│  │ • Pattern       │   │ • Decomposition │   │ • Inversion     │           │
│  │   matching      │   │ • Refined       │   │ • FCA lattice   │           │
│  │ • Heuristic     │   │   salience      │   │ • Full AIT      │           │
│  │   salience      │   │                 │   │   analysis      │           │
│  └─────────────────┘   └─────────────────┘   └─────────────────┘           │
│              │                     │                     │                  │
│              └─────────────────────┼─────────────────────┘                  │
│                                    ▼                                        │
│  ┌───────────────────────────────────────────────────────────────────────┐ │
│  │                    SYNTHESIS LAYER                                    │ │
│  │                                                                       │ │
│  │  Algorithm Crystallization: When K(repr) minimal, algorithm visible   │ │
│  │  Code Generation: Emit Loom code from structural insight              │ │
│  │  Certification: Export to Lean for formal verification                │ │
│  └───────────────────────────────────────────────────────────────────────┘ │
│                                    │                                        │
│                                    ▼                                        │
│  ┌───────────────────────────────────────────────────────────────────────┐ │
│  │                    VERIFICATION LAYER                                 │ │
│  │                                                                       │ │
│  │  Tiered: Monsters → Random → SMT → Lean                               │ │
│  │  Structural: Verify via invariants, not just testing                  │ │
│  └───────────────────────────────────────────────────────────────────────┘ │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

### 3.2 MAE Component Integration

| Layer | MAE Component | Upgrade |
|-------|---------------|---------|
| Lightweight | PatternClassifier | Add basic metrics |
| Moderate | PatternClassifier | Add K(I), symmetry, decomposition |
| Deep | EquivalentStructureFinder | Add structure function, inversion |
| Synthesis | Transformer | Add crystallization, Lean export |

### 3.3 Information Flow

```
Instance I
    │
    ▼
┌─────────────────────────────────────────┐
│ Layer 1: Instance Space (Always Active) │
│ • Store instance                        │
│ • Compute basic morphisms               │
│ • Track solution space (if known)       │
└─────────────────────────────────────────┘
    │
    ▼
┌─────────────────────────────────────────┐
│ Layer 2: Measurement (Mode-Dependent)   │
│                                         │
│ Lightweight: size, degree, known props  │
│ Moderate: K(I), Aut(I), decomposition   │
│ Deep: h(I), adjunction, inversion       │
└─────────────────────────────────────────┘
    │
    ▼
┌─────────────────────────────────────────┐
│ Layer 3: Representation (Mode-Dependent)│
│                                         │
│ Lightweight: known enrichments only     │
│ Moderate: systematic enrichment search  │
│ Deep: speculative enrichment, inversion │
└─────────────────────────────────────────┘
    │
    ▼
┌─────────────────────────────────────────┐
│ Layer 4: Pattern Detection              │
│                                         │
│ Find invariants across instance family  │
│ Form conjectures as categorical stmts   │
│ Track salience of discovered patterns   │
└─────────────────────────────────────────┘
    │
    ▼
┌─────────────────────────────────────────┐
│ Layer 5: Algorithm Crystallization      │
│                                         │
│ When minimal K(repr) found:             │
│ • Algorithm becomes "visible"           │
│ • Extract executable procedure          │
│ • Generate correctness claim            │
└─────────────────────────────────────────┘
    │
    ▼
┌─────────────────────────────────────────┐
│ Layer 6: Certification                  │
│                                         │
│ Export to Lean                          │
│ Generate proof obligations              │
│ Verify bounds formally                  │
└─────────────────────────────────────────┘
```

## 4. Core Algorithms

### 4.1 Kolmogorov Approximation

**Critical Insight (Bertram):** Naive compression of graphs with random NodeIDs yields spuriously high K(x). Canonical serialization is required.

**Refinement (Bertram/Claude):** Nauty is O(2^n) worst-case. Use adaptive timeout, not fixed thresholds. Size alone doesn't predict difficulty—graph structure matters.

```rust
/// Canonicalization strategies by analysis mode
pub enum CanonicalizationStrategy {
    /// Fast hash-based (O(n log n)) - Lightweight mode
    ColorRefinement,
    /// 1-WL stable coloring (O(n log n)) - Moderate mode
    WeisfeilerLeman,
    /// Full canonical form (nauty) with adaptive timeout - Deep/Exhaustive mode
    NautyCanonical,
}

impl PCG {
    /// Canonical serialization with adaptive timeout for Nauty
    pub fn canonical_serialize(&self, mode: AnalysisMode) -> Vec<u8> {
        match mode {
            AnalysisMode::Lightweight => {
                let colors = self.compute_1wl_colors();
                self.serialize_by_color_order(&colors)
            }
            AnalysisMode::Moderate => {
                let stable_colors = self.compute_stable_wl_colors();
                self.serialize_by_color_order(&stable_colors)
            }
            AnalysisMode::Deep | AnalysisMode::Exhaustive => {
                // Adaptive timeout based on size AND structure
                let timeout = self.estimate_nauty_budget();
                match self.try_nauty_canonical(timeout) {
                    Ok(canonical) => canonical,
                    Err(Timeout) => {
                        tracing::debug!("Nauty timeout after {:?}, falling back to 1-WL", timeout);
                        let stable_colors = self.compute_stable_wl_colors();
                        self.serialize_by_color_order(&stable_colors)
                    }
                }
            }
        }
    }

    /// Estimate Nauty time budget based on graph structure
    /// Regular graphs are harder; trees are easy
    fn estimate_nauty_budget(&self) -> Duration {
        let n = self.node_count();
        let regularity = self.degree_variance();

        // Base: 1ms per 100 nodes
        let base_ms = (n as f64 / 100.0).max(1.0);

        // Reduce budget for regular-looking graphs (Nauty's hard cases)
        let regularity_factor = if regularity < 0.1 { 0.1 } else { 1.0 };

        Duration::from_millis((base_ms * regularity_factor * 100.0) as u64)
            .min(Duration::from_millis(500)) // Hard cap: never wait > 500ms
    }
}

/// Mode-aware Kolmogorov approximation with canonical serialization
pub fn kolmogorov_approx(pcg: &PCG, mode: AnalysisMode) -> f64 {
    let canonical = pcg.canonical_serialize(mode);
    let compressed = lz4_flex::compress_prepend_size(&canonical);
    compressed.len() as f64 / canonical.len() as f64
}
```

**Graceful Degradation Chain:** Nauty crash → 1-WL → degree-sequence hash.

### 4.2 Structure Function Approximation

```rust
/// Approximate the structure function h(x)
/// Returns estimate of "structural depth"
pub fn structure_function_approx(pcg: &PCG) -> f64 {
    // Find candidate models S of increasing complexity
    let mut best_h = f64::MAX;

    for complexity_budget in 1..MAX_MODEL_COMPLEXITY {
        // Find simplest model S with K(S) ≤ budget that contains pcg
        if let Some(model) = find_model(pcg, complexity_budget) {
            let k_model = kolmogorov_approx(&model);
            let log_model_size = (model.cardinality() as f64).log2();
            let h = log_model_size;

            // Check if this is a valid sufficient statistic
            let k_pcg = kolmogorov_approx(pcg);
            if (k_model + log_model_size - k_pcg).abs() < EPSILON {
                best_h = best_h.min(h);
            }
        }
    }

    best_h
}
```

### 4.3 Symmetry Analysis

**Critical Insight (Bertram):** Full automorphism computation is GI-complete. Use 1-WL fast path with nauty timeout protection.

```rust
/// Symmetry computation tier
pub enum SymmetryTier {
    ColorRefinement,    // O(n log n) - Lightweight/Moderate
    FullAutomorphism,   // nauty with timeout - Deep/Exhaustive
}

/// Tiered symmetry computation
pub fn compute_symmetry(graph: &PCG, mode: AnalysisMode) -> SymmetryInfo {
    match mode {
        AnalysisMode::Lightweight | AnalysisMode::Moderate => {
            // 1-WL color refinement - fast approximation
            let colors = compute_1wl_colors(graph);
            let color_classes = count_unique(&colors);

            // Warn if likely regular graph (1-WL blind spot)
            if is_likely_regular(graph, &colors) {
                tracing::debug!("Regular graph detected, 1-WL may underestimate symmetry");
            }

            SymmetryInfo {
                tier: SymmetryTier::ColorRefinement,
                orbit_count: color_classes,
                symmetry_entropy: estimate_symmetry_from_colors(graph.node_count(), color_classes),
                aut_generators: None,
            }
        }
        AnalysisMode::Deep | AnalysisMode::Exhaustive => {
            // Full automorphism via nauty with timeout protection
            match compute_automorphism_with_timeout(graph, NAUTY_TIMEOUT) {
                Ok(aut) => SymmetryInfo {
                    tier: SymmetryTier::FullAutomorphism,
                    orbit_count: aut.orbits().len(),
                    symmetry_entropy: (aut.order() as f64).log2() / (graph.node_count() as f64).log2(),
                    aut_generators: Some(aut.generators()),
                },
                Err(Timeout) => {
                    tracing::warn!("nauty timeout, falling back to 1-WL");
                    compute_symmetry(graph, AnalysisMode::Moderate)
                }
            }
        }
    }
}

/// 1-WL color refinement (O(n log n))
pub fn compute_1wl_colors(graph: &PCG) -> HashMap<NodeId, u64> {
    let mut colors: HashMap<NodeId, u64> = graph.nodes()
        .map(|n| (n.id, hash_node_type(&n)))
        .collect();

    loop {
        let mut new_colors = HashMap::new();
        let mut changed = false;

        for node in graph.nodes() {
            let mut neighbor_colors: Vec<u64> = graph.neighbors(node.id)
                .map(|n| colors[&n])
                .collect();
            neighbor_colors.sort();

            let new_color = hash_color_tuple(colors[&node.id], &neighbor_colors);
            if new_color != colors[&node.id] {
                changed = true;
            }
            new_colors.insert(node.id, new_color);
        }

        colors = new_colors;
        if !changed { break; }
    }
    colors
}
```

### 4.4 Adjunction Detection (CEGIS-Enhanced)

**Critical Insight (Bertram):** Testing on a few diagrams gives false confidence. Use CEGIS adversarial search to actively try to BREAK the adjunction assumption.

**Safety Refinement (Bertram):** Adversarial diagrams must be resource-bounded. Unbounded generation can crash the compiler.

```rust
/// Resource envelope for CEGIS adversarial testing
pub struct CEGISBudget {
    pub max_diagram_nodes: usize,           // Default: 10_000
    pub max_diagram_memory_bytes: usize,    // Default: 100 MB
    pub max_test_time_per_diagram: Duration, // Default: 1s
    pub max_total_cegis_time: Duration,      // Default: 30s
    pub max_cegis_attempts: usize,           // Default: 50
}

impl Default for CEGISBudget {
    fn default() -> Self {
        Self {
            max_diagram_nodes: 10_000,
            max_diagram_memory_bytes: 100 * 1024 * 1024,
            max_test_time_per_diagram: Duration::from_secs(1),
            max_total_cegis_time: Duration::from_secs(30),
            max_cegis_attempts: 50,
        }
    }
}

/// Adjunction verification status
pub enum AdjunctionStatus {
    Certified,          // Formally verified (rare)
    HighConfidence,     // Survived CEGIS adversarial testing
    ModerateConfidence, // Use with runtime fallback
    Violated,           // Known counterexample exists
}

/// Result of CEGIS-enhanced adjunction verification
pub struct AdjunctionVerification {
    pub status: AdjunctionStatus,
    pub confidence: f64,
    pub diagrams_tested: usize,
    pub cegis_attempts: usize,
    pub counterexample: Option<Diagram>,
}

impl Controller {
    /// Verify adjunction with CEGIS adversarial testing (resource-bounded)
    pub fn verify_adjunction_cegis(
        &mut self,
        domain: &impl ProblemDomain,
        budget: &CEGISBudget,
    ) -> AdjunctionVerification {
        let start = Instant::now();

        // Phase 1: Initial positive testing
        let initial_diagrams = self.generate_test_diagrams(domain, INITIAL_DIAGRAM_COUNT);
        let mut passed = 0;

        for diagram in &initial_diagrams {
            if start.elapsed() > budget.max_total_cegis_time {
                break; // Time budget exhausted
            }
            match self.test_colimit_preservation_bounded(domain, diagram, budget) {
                Ok(()) => passed += 1,
                Err(cex) => return AdjunctionVerification {
                    status: AdjunctionStatus::Violated,
                    counterexample: Some(cex),
                    ..Default::default()
                },
            }
        }

        // Phase 2: CEGIS adversarial search - try to BREAK the assumption
        for attempt in 0..budget.max_cegis_attempts {
            if start.elapsed() > budget.max_total_cegis_time {
                break; // Time budget exhausted
            }

            // Generate adversarial diagram WITH resource filtering
            let adversarial = match self.synthesize_adversarial_diagram_bounded(domain, budget) {
                Some(d) => d,
                None => continue, // All candidates exceeded budget
            };

            match self.test_colimit_preservation_bounded(domain, &adversarial, budget) {
                Ok(()) => passed += 1,
                Err(cex) => return AdjunctionVerification {
                    status: AdjunctionStatus::Violated,
                    cegis_attempts: attempt + 1,
                    counterexample: Some(cex),
                    ..Default::default()
                },
            }
        }

        // Survived all tests
        let confidence = compute_confidence(passed, budget.max_cegis_attempts);
        AdjunctionVerification {
            status: if confidence > 0.95 { AdjunctionStatus::HighConfidence }
                    else { AdjunctionStatus::ModerateConfidence },
            confidence,
            diagrams_tested: passed,
            cegis_attempts: budget.max_cegis_attempts,
            counterexample: None,
        }
    }

    /// Generate adversarial diagram with resource bounds enforced BEFORE testing
    fn synthesize_adversarial_diagram_bounded(
        &self,
        domain: &impl ProblemDomain,
        budget: &CEGISBudget,
    ) -> Option<Diagram> {
        let candidates = [
            self.generate_extreme_size_diagram(domain),
            self.generate_high_symmetry_diagram(domain),
            self.generate_complex_gluing_diagram(domain),
            self.monster_inspired_diagram(domain),
        ];

        // Filter by resource budget BEFORE testing
        candidates.into_iter()
            .filter(|d| d.node_count() <= budget.max_diagram_nodes)
            .filter(|d| d.estimated_memory() <= budget.max_diagram_memory_bytes)
            .max_by_key(|d| self.estimate_breaking_potential(d))
    }
}

/// Runtime fallback for moderate-confidence adjunctions
pub fn solve_with_adjunction_fallback<D: ProblemDomain>(
    instance: &D::Instance,
    status: AdjunctionStatus,
) -> D::Solution {
    match status {
        AdjunctionStatus::Certified | AdjunctionStatus::HighConfidence => {
            divide_and_conquer(instance)
        }
        AdjunctionStatus::ModerateConfidence => {
            // Run both, verify D&C result
            let (dc_result, direct_result) = rayon::join(
                || divide_and_conquer(instance),
                || direct_solve(instance),
            );
            if verify_solution(instance, &dc_result) { dc_result } else { direct_result }
        }
        AdjunctionStatus::Violated => direct_solve(instance),
    }
}
```

### 4.5 Program Inversion

```rust
/// Run E-Graph "backward" to find generators
pub fn invert_to_generator(
    egraph: &mut EGraph,
    target: Id,
) -> Vec<GeneratorCandidate> {
    let mut candidates = vec![];

    // Find all rules that could have PRODUCED target
    for rule in egraph.rules() {
        if let Some(inverse) = rule.inverse() {
            // Apply inverse rule
            let matches = inverse.search(egraph, target);
            for m in matches {
                let generator = extract_generator(egraph, m);
                candidates.push(generator);
            }
        }
    }

    // Rank by simplicity (Kolmogorov)
    candidates.sort_by(|a, b| {
        kolmogorov_approx(a).partial_cmp(&kolmogorov_approx(b)).unwrap()
    });

    candidates
}
```

## 5. Controller Protocol

### 5.1 Main Exploration Loop

```rust
impl Controller {
    pub fn explore(&mut self, problem: &Problem) -> ExplorationResult {
        self.mode = AnalysisMode::Lightweight;
        let mut iterations_without_progress = 0;

        loop {
            // Run analysis at current mode
            let insights = self.analyze_at_current_mode(problem);

            // Check for progress
            if insights.made_progress() {
                iterations_without_progress = 0;
                self.record_progress(&insights);

                // Maybe relax if we have enough
                if self.sufficient_progress() {
                    return self.crystallize_result();
                }
            } else {
                iterations_without_progress += 1;
            }

            // Engagement decision
            match self.decide_engagement(iterations_without_progress, &insights) {
                EngagementDecision::Upgrade(new_mode) => {
                    self.mode = new_mode;
                    iterations_without_progress = 0;
                }
                EngagementDecision::Downgrade(new_mode) => {
                    self.mode = new_mode;
                }
                EngagementDecision::Terminate(reason) => {
                    return self.finalize(reason);
                }
                EngagementDecision::Continue => {}
            }

            // Budget check
            if self.budget_exhausted() {
                return self.finalize(TerminationReason::BudgetExhausted);
            }
        }
    }

    fn decide_engagement(
        &self,
        stuck_count: usize,
        insights: &Insights,
    ) -> EngagementDecision {
        // Upgrade triggers
        if stuck_count > STUCK_THRESHOLD && self.mode < AnalysisMode::Deep {
            return EngagementDecision::Upgrade(self.mode.next());
        }

        if insights.high_value_target_found() && self.mode < AnalysisMode::Deep {
            return EngagementDecision::Upgrade(AnalysisMode::Deep);
        }

        // Downgrade triggers
        if self.mode > AnalysisMode::Lightweight {
            if insights.diminishing_returns() {
                return EngagementDecision::Downgrade(self.mode.prev());
            }
        }

        // Structure function filter (only in Deep mode)
        if self.mode == AnalysisMode::Deep {
            if self.should_engage_structure_analysis(&insights.current_target) {
                // Already in deep, but now focus on high-structure targets
                self.apply_structure_function_filter(&mut insights.targets);
            }
        }

        EngagementDecision::Continue
    }
}
```

### 5.2 Mode-Specific Analysis

```rust
impl Controller {
    fn analyze_at_current_mode(&self, problem: &Problem) -> Insights {
        match self.mode {
            AnalysisMode::Lightweight => {
                // Cheap, broad analysis
                Insights {
                    metrics: self.compute_surface_metrics(problem),
                    patterns: self.match_known_patterns(problem),
                    salience: self.estimate_salience_heuristic(problem),
                    ..Default::default()
                }
            }

            AnalysisMode::Moderate => {
                // More expensive, focused analysis
                let k = kolmogorov_approx(&problem.instance);
                let sym = symmetry_analysis(&problem.instance);
                let decomp = decomposition_analysis(&problem.instance);

                Insights {
                    kolmogorov: Some(k),
                    symmetry: Some(sym),
                    decomposition: Some(decomp),
                    salience: self.compute_salience_from_small_instances(problem),
                    ..Default::default()
                }
            }

            AnalysisMode::Deep => {
                // Expensive, deep analysis
                let h = structure_function_approx(&problem.pcg);
                let adj = check_colimit_preservation(&problem.class, &self.test_diagrams);
                let generators = invert_to_generator(&mut self.egraph, problem.id);

                Insights {
                    structure_function: Some(h),
                    adjunction: Some(adj),
                    generators: Some(generators),
                    ..Default::default()
                }
            }

            AnalysisMode::Exhaustive => {
                // Full AIT analysis
                let amss = find_algorithmic_minimal_sufficient_statistic(problem);
                let fca = build_formal_concept_lattice(problem);
                let transfer = analyze_cross_domain_transfer(problem);

                Insights {
                    sufficient_statistic: Some(amss),
                    concept_lattice: Some(fca),
                    transfer_opportunities: Some(transfer),
                    ..Default::default()
                }
            }
        }
    }
}
```

## 6. Salience Computation

### 6.1 The Salience Problem

We want: `Salience(X) = I(Solution; X) / H(Solution)`

Problem: We don't know the Solution for large instances!

### 6.2 Resolution: Small Instance Bootstrap

```rust
/// Compute salience from small instances where solutions are known
pub fn compute_salience_from_small_instances(
    enrichment: &Enrichment,
    instance_family: &InstanceFamily,
) -> SalienceEstimate {
    // Get small instances where we can brute-force solutions
    let small_instances: Vec<_> = instance_family
        .instances()
        .filter(|i| i.size() <= MAX_BRUTE_FORCE_SIZE)
        .collect();

    let mut correlations = vec![];

    for instance in &small_instances {
        // Compute enrichment
        let enriched = enrichment.apply(instance);

        // Get all solutions (brute force feasible)
        let solutions = brute_force_solutions(instance);

        // Measure correlation between enrichment properties and solution
        let correlation = measure_structure_solution_correlation(
            &enriched,
            &solutions,
        );

        correlations.push(correlation);
    }

    SalienceEstimate {
        mean: correlations.iter().sum::<f64>() / correlations.len() as f64,
        variance: compute_variance(&correlations),
        sample_size: small_instances.len(),
        // Inductive assumption: pattern scales to large instances
        confidence: confidence_from_sample_size(small_instances.len()),
    }
}
```

### 6.3 Salience-Guided Enrichment Selection

```rust
/// Select enrichments based on salience
pub fn select_high_salience_enrichments(
    available: &[Enrichment],
    family: &InstanceFamily,
    top_k: usize,
) -> Vec<(Enrichment, SalienceEstimate)> {
    let mut scored: Vec<_> = available.iter()
        .map(|e| {
            let salience = compute_salience_from_small_instances(e, family);
            (e.clone(), salience)
        })
        .collect();

    // Sort by salience mean, considering confidence
    scored.sort_by(|a, b| {
        let score_a = a.1.mean * a.1.confidence;
        let score_b = b.1.mean * b.1.confidence;
        score_b.partial_cmp(&score_a).unwrap()
    });

    scored.into_iter().take(top_k).collect()
}
```

## 7. Verification Pipeline

### 7.1 Tiered Verification

```rust
pub enum VerificationTier {
    /// Tier 0.5: Check against monster library (<1s)
    MonsterCheck,
    /// Tier 1: Random testing on instances (<10s)
    RandomTesting { samples: usize },
    /// Tier 2: SMT bounded model checking (<60s)
    SMTBounded { max_size: usize },
    /// Tier 3: Full Lean proof (minutes-hours)
    LeanProof,
}

pub async fn verify_tiered(
    claim: &Claim,
    max_tier: VerificationTier,
) -> VerificationResult {
    // Tier 0.5: Monster check
    if let Some(cex) = monster_library.check(claim) {
        return VerificationResult::Refuted { tier: 0.5, cex };
    }
    if max_tier == VerificationTier::MonsterCheck {
        return VerificationResult::PassedTier(0.5);
    }

    // Tier 1: Random testing
    if let Some(cex) = random_test(claim, 1000) {
        return VerificationResult::Refuted { tier: 1.0, cex };
    }
    if max_tier == VerificationTier::RandomTesting { .. } {
        return VerificationResult::PassedTier(1.0);
    }

    // Tier 2: SMT
    match smt_verify_bounded(claim, MAX_SMT_SIZE).await {
        SMTResult::Unsat => {} // Continue to next tier
        SMTResult::Sat(cex) => {
            return VerificationResult::Refuted { tier: 2.0, cex };
        }
        SMTResult::Unknown => {
            return VerificationResult::Unknown { tier: 2.0 };
        }
    }
    if max_tier == VerificationTier::SMTBounded { .. } {
        return VerificationResult::PassedTier(2.0);
    }

    // Tier 3: Lean
    match lean_verify(claim).await {
        LeanResult::Proved(proof) => {
            VerificationResult::Proved { tier: 3.0, proof }
        }
        LeanResult::Failed(err) => {
            VerificationResult::Unknown { tier: 3.0, reason: err }
        }
    }
}
```

## 8. Persistent Meta-Conjectures

**Critical Insight (Bertram):** Controller state resets every run. It doesn't learn "When I see high symmetry, group theory works." Meta-conjectures persist this knowledge.

### 8.1 Meta-Conjecture Schema

```rust
/// A meta-level conjecture about WHEN strategies work
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaConjecture {
    pub id: MetaConjectureId,
    pub condition: MetaCondition,
    pub action: MetaAction,
    pub evidence: MetaEvidence,
    pub status: ConjectureStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MetaCondition {
    HasProperty(StructuralProperty),
    MetricThreshold { metric: MetricType, threshold: f64, direction: Ordering },
    And(Box<MetaCondition>, Box<MetaCondition>),
    Or(Box<MetaCondition>, Box<MetaCondition>),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MetaAction {
    EngageMode(AnalysisMode),
    TryEnrichment(EnrichmentId),
    TryTemplate(TemplateId),
    SkipApproach(ApproachId),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetaEvidence {
    pub condition_count: usize,
    pub success_count: usize,
    pub failure_count: usize,
    pub examples: Vec<InstanceId>,
}

impl MetaEvidence {
    pub fn success_rate(&self) -> f64 {
        if self.condition_count == 0 { return 0.5; }
        self.success_count as f64 / self.condition_count as f64
    }

    pub fn confidence(&self) -> f64 {
        let alpha = self.success_count as f64 + 1.0;
        let beta = self.failure_count as f64 + 1.0;
        1.0 - (2.0 / (alpha + beta))
    }
}
```

### 8.2 Persistent Ledger

**Refinement (Bertram/Claude):** Synchronous saves on every observation could block optimization. However, full WAL is overkill. Use periodic batching instead—simple, low overhead, acceptable data loss on crash.

```rust
/// Extended ConjectureLedger with meta-conjecture support and batched persistence
pub struct PersistentLedger {
    db_path: PathBuf,
    conjectures: Vec<Conjecture>,
    meta_conjectures: Vec<MetaConjecture>,
    session_history: Vec<SessionRecord>,

    // Batching state
    pending_writes: usize,
    last_flush: Instant,
}

/// Persistence configuration
pub struct PersistenceConfig {
    pub batch_size: usize,           // Flush after N observations (default: 10)
    pub flush_interval: Duration,    // Flush after duration (default: 30s)
}

impl Default for PersistenceConfig {
    fn default() -> Self {
        Self {
            batch_size: 10,
            flush_interval: Duration::from_secs(30),
        }
    }
}

impl PersistentLedger {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        if path.as_ref().exists() {
            let data = std::fs::read(&path)?;
            let mut ledger: Self = bincode::deserialize(&data)?;
            ledger.last_flush = Instant::now();
            ledger.pending_writes = 0;
            Ok(ledger)
        } else {
            Ok(Self::new_with_initial_meta_conjectures(path.as_ref().to_path_buf()))
        }
    }

    pub fn save(&mut self) -> Result<()> {
        let data = bincode::serialize(self)?;
        std::fs::write(&self.db_path, data)?;
        self.pending_writes = 0;
        self.last_flush = Instant::now();
        Ok(())
    }

    /// Record observation with batched persistence
    pub fn record_observation(&mut self, obs: Observation, config: &PersistenceConfig) {
        // Update in-memory state
        for mc in &mut self.meta_conjectures {
            if mc.condition.matches(&obs.context) {
                mc.evidence.condition_count += 1;
                if obs.outcome.succeeded() {
                    mc.evidence.success_count += 1;
                } else {
                    mc.evidence.failure_count += 1;
                }
            }
        }

        // Maybe discover new meta-conjectures
        if let Some(new_mc) = self.discover_meta_conjecture(&obs) {
            self.meta_conjectures.push(new_mc);
        }

        self.pending_writes += 1;

        // Batched flush: by count OR by time
        if self.pending_writes >= config.batch_size
           || self.last_flush.elapsed() > config.flush_interval {
            let _ = self.save(); // Ignore errors during batch save
        }
    }

    /// Get recommendations for current context
    pub fn get_recommendations(&self, context: &ExplorationContext) -> Vec<(MetaAction, f64)> {
        self.meta_conjectures.iter()
            .filter(|mc| mc.condition.matches(context))
            .filter(|mc| mc.evidence.confidence() > MIN_CONFIDENCE)
            .map(|mc| (mc.action.clone(), mc.evidence.success_rate()))
            .collect()
    }
}

// Always save on drop to minimize data loss
impl Drop for PersistentLedger {
    fn drop(&mut self) {
        if self.pending_writes > 0 {
            let _ = self.save();
        }
    }
}
```

**Trade-off:** On crash, lose at most `batch_size` observations. This is acceptable for meta-conjectures which accumulate over many runs.

### 8.3 Initial Meta-Conjectures

```rust
fn initial_meta_conjectures() -> Vec<MetaConjecture> {
    vec![
        MetaConjecture {
            condition: MetaCondition::MetricThreshold {
                metric: MetricType::SymmetryEntropy,
                threshold: 0.7,
                direction: Ordering::Greater,
            },
            action: MetaAction::TryEnrichment(EnrichmentId::GroupOrbit),
            evidence: MetaEvidence::prior(),
            ..Default::default()
        },
        MetaConjecture {
            condition: MetaCondition::MetricThreshold {
                metric: MetricType::DecompositionEntropy,
                threshold: 0.3,
                direction: Ordering::Less,
            },
            action: MetaAction::TryTemplate(TemplateId::DivideAndConquer),
            evidence: MetaEvidence::prior(),
            ..Default::default()
        },
        MetaConjecture {
            condition: MetaCondition::HasProperty(StructuralProperty::MatroidStructure),
            action: MetaAction::TryTemplate(TemplateId::Greedy),
            evidence: MetaEvidence::prior(),
            ..Default::default()
        },
    ]
}
```

## 9. Observability and Diagnostics

**Added based on Claude's review:** The Controller should emit metrics for operational visibility and debugging.

```rust
/// Metrics emitted by the Controller for observability
pub struct ControllerMetrics {
    // Canonicalization
    pub nauty_calls: Counter,
    pub nauty_timeouts: Counter,
    pub wl_fallbacks: Counter,

    // CEGIS
    pub cegis_counterexamples_found: Counter,
    pub cegis_budget_exhausted: Counter,
    pub adversarial_diagrams_filtered: Counter,

    // Meta-conjectures
    pub meta_conjecture_hits: Counter,
    pub meta_conjecture_misses: Counter,
    pub recommendations_followed: Counter,
    pub recommendations_ignored: Counter,

    // Mode transitions
    pub mode_upgrades: Counter,
    pub mode_downgrades: Counter,
    pub stuck_detections: Counter,
}

impl Controller {
    pub fn emit_metrics(&self) -> ControllerMetrics {
        // Emit via tracing spans or metrics crate
    }
}
```

**Determinism:** CEGIS adversarial synthesis should use seedable RNG for reproducibility:

```rust
pub struct CEGISConfig {
    pub budget: CEGISBudget,
    pub rng_seed: Option<u64>,  // None = random, Some(n) = deterministic
}
```

## 10. Domain Generality

### 10.1 Parameterized Design

All components are parameterized by:

```rust
trait ProblemDomain {
    type Instance;
    type Solution;
    type Morphism;

    fn instances() -> impl Iterator<Item = Self::Instance>;
    fn morphism(from: &Self::Instance, to: &Self::Instance) -> Option<Self::Morphism>;
    fn solve_small(instance: &Self::Instance) -> Vec<Self::Solution>;
}

trait EnrichmentLibrary<D: ProblemDomain> {
    fn available_enrichments() -> Vec<Enrichment<D>>;
}
```

### 10.2 No Domain-Specific Hardcoding

The system should work equally on:
- Graph optimization (TSP, coloring, covering)
- Constraint satisfaction (SAT, CSP)
- Number theory (factoring, primality)
- Algebra (group, ring computations)
- Geometry (packing, covering)

Without modification for each domain.

## 11. Phase 33: Causal Attribution Engine

**Status:** ✅ IMPLEMENTED (Phase 33)

Phase 33 introduced a **Causal Attribution Engine** that transforms the PCG (Program Causal Graph) into an introspective reasoning system.

### 11.1 Trace Reification Architecture

Every LoomLab execution produces a **Decision Graph** - a reified trace of all decisions made:

```loom
-- stdlib/loomlab/causality/trace.loom

data{TraceNode,
  Metric(MetricID, Float),           -- A measurement
  Predicate(OpCode, List(TraceIndex), Bool),  -- A comparison
  Decision(TraceIndex, Bool, Nat),   -- The pivot point
  Action(Operation, Float)           -- Effect on state
}

struct{DecisionGraph,
  nodes: List(TraceNode),
  dependents: List(List(TraceIndex)),  -- Backward adjacency
  final_score: Float
}

fn{reify_trace, {trace: ExecutionTrace}, DecisionGraph,
  -- The PCG already has the dependency structure
  DecisionGraph{
    nodes: map(to_trace_node, trace.pcg_nodes),
    dependents: trace.pcg_nodes.dependency_graph,
    final_score: trace.outcome}}
```

**Key Insight**: Because Loom programs compile to a PCG, the causal structure is **already present** - we just need to read it.

### 11.2 Credit Attribution via Shapley Values

Credit flows **backward** through the Decision Graph:

```loom
-- stdlib/loomlab/causality/attribution.loom

fn{assign_credit, {graph: DecisionGraph, score: Float}, Map(MetricID, Float),
  let node_scores = replicate(length(graph.nodes), 0.0) in

  -- Backpropagate score from Actions to Metrics
  fold_backward(graph.nodes, node_scores, {i, scores},
    let node = graph.nodes[i] in
    let current_credit = if{is_action(node), score, scores[i]} in

    match{node,
      case{Decision(predicate, _, _),
        -- All credit flows to the predicate
        update(scores, predicate, add(scores[predicate], current_credit))},

      case{Predicate(_, inputs, _),
        -- Split credit among inputs
        let share = div(current_credit, length(inputs)) in
        fold(inputs, scores, {inp, s} update(s, inp, add(s[inp], share)))},

      case{Metric(id, _),
        accumulate_metric_credit(id, current_credit)},

      case{_, scores}})}
```

**This is NOT statistical correlation** - it is **structural causation** from the PCG topology.

For complex graphs, Shapley approximation provides fair credit:
```loom
fn{shapley_approximate, {graph: DecisionGraph, node: TraceIndex, samples: Nat}, Float,
  -- Monte Carlo approximation of marginal contribution
  mean(map(range(samples), {_}
    let coalition = random_subset(parents(graph, node)) in
    marginal_contribution(graph, node, coalition)))}
```

### 11.3 Fork Experiments for Causal Inference

When credit is ambiguous (two metrics highly correlated), the **Intervener** runs experiments:

```loom
-- stdlib/loomlab/causality/intervener.loom

data{ForkResult,
  SameDecision,       -- Perturbation was ignored
  DifferentDecision   -- Perturbation changed outcome
}

fn{fork_experiment, {state: State, metric_to_test: MetricID, perturbation: Float}, ForkResult,
  -- Branch A: Standard logic
  let decision_a = make_decision(state) in

  -- Branch B: Perturb the metric value
  let perturbed_state = perturb_metric(state, metric_to_test, perturbation) in
  let decision_b = make_decision(perturbed_state) in

  if{eq(decision_a, decision_b),
    ForkResult.SameDecision,      -- NOT causal
    ForkResult.DifferentDecision}}  -- IS causal
```

The Intervener runs in the background, building a **Causal Ledger** of verified causal relationships.

### 11.4 Formal Concept Analysis for Meta-Rule Extraction

Discovered causal relationships are mined into **meta-rules** via Formal Concept Analysis:

```loom
-- stdlib/loomlab/causality/policy_lattice.loom

struct{MetaRule,
  preconditions: Set(TopologicalPredicate),
  metric: MetricID,
  confidence: Float
}

fn{mine_meta_rules, {ledger: CausalLedger}, List(MetaRule),
  -- Build formal context: (trace_id, metric, outcome)
  let context = build_fca_context(ledger.traces) in

  -- Compute concept lattice
  let lattice = formal_concept_analysis(context) in

  -- Extract implications as rules
  let rules = extract_implications(lattice) in

  filter({r} greater(r.confidence, 0.7), rules)}
```

**Example discovered rules:**
- "Ignore Greedy when TropicalBetti > 0" (glassy landscape)
- "Trust SpectralGap only when CM check passed"
- "Ignore Algebra when GraphDensity < 0.1" (sparse graph)

### 11.5 Implementation Files

| File | Purpose |
|------|---------|
| `stdlib/loomlab/causality/trace.loom` | TraceNode, DecisionGraph, reify_trace |
| `stdlib/loomlab/causality/attribution.loom` | assign_credit, backward flow |
| `stdlib/loomlab/causality/intervener.loom` | Fork experiments |
| `stdlib/loomlab/causality/policy_lattice.loom` | FCA meta-rule mining |
| `stdlib/loomlab/causality/sinkhorn_credit.loom` | Entropy-regularized transport |
| `stdlib/loomlab/causality/antinomy.loom` | Conflict cohomology |

---

## 12. Success Criteria

### 12.1 Quantitative

- Controller correctly engages/relaxes analysis modes
- Structure function filters reduce wasted computation by >50%
- Salience predictions from small instances validate on medium instances
- At least one non-trivial algorithm derived from structural insight
- Phase 33: Credit attribution > 0.8 correlation with actual causality
- Phase 33: Meta-rule precision > 0.7 on held-out traces

### 12.2 Qualitative

- System explains WHY it chose a particular analysis depth
- Insights are categorical/structural, not pattern-matched
- Cross-domain transfer opportunities are identified
- Generated algorithms have structural correctness justifications
- Phase 33: Transparent causality - credit flows through PCG, not statistical inference
- Phase 33: Policy learning - system discovers contextual meta-rules automatically

## 13. Conclusion

LoomLab transforms the Loom compiler into a Complexity Observatory:

1. **Kolmogorov via Compilation** - The compiler IS the complexity measure
2. **Controller-Managed Depth** - Analysis engages/relaxes based on results
3. **Structure Function Filter** - Focus expensive analysis on high-structure targets
4. **Categorical Insight** - Adjunctions yield divide-and-conquer automatically
5. **Information-Theoretic Grounding** - Every decision backed by AIT measures

The key innovation is making deep analysis OPTIONAL and Controller-managed, rather than mandatory. This allows broad, cheap exploration by default with surgical deep analysis when needed.

---

## Appendix A: Module Structure

```
src/loomlab/
├── mod.rs              # Module exports
├── solver.rs           # SMT solver portfolio (Z3 integration)
├── ledger.rs           # Conjecture ledger (persistent speculation)
├── prober.rs           # Feature probing (triangle inequality, etc.)
├── cegis.rs            # Counter-Example Guided Inductive Synthesis
├── ilp.rs              # Inductive Logic Programming
├── transport.rs        # Categorical Transport via functors
├── explorer.rs         # Combinatorial Explorer
├── decomposer.rs       # Problem Decomposer (Phase 1-2)
├── matroid.rs          # Matroid Detection (Phase 2.5)
├── dreamcoder.rs       # DreamCoder Wake/Sleep (Phase 3)
├── monsters.rs         # Library of Monsters (Phase 3)
├── blind_explorer.rs   # Blind pattern discovery
├── hypothesis.rs       # Hypothesis generation
├── tsp_mapping.rs      # TSP-specific sheaf mapping
├── session_graph.rs    # Session state persistence
├── egraph_store.rs     # E-graph persistence
└── sheaf/              # Sheaf infrastructure (Phase 23)
    ├── cellular.rs     # CellularSheaf (stalks, restriction maps)
    ├── stalk.rs        # Stalk (local solution space)
    ├── blackboard.rs   # Blackboard event system
    ├── hodge.rs        # Hodge decomposition (consistency)
    └── persistence.rs  # Sheaf persistence
```

## Appendix B: Matroid Detection

### B.1 Core Insight

**If a problem has matroid structure, greedy algorithms are optimal.**

This is a powerful result: detecting matroid structure automatically determines the optimal algorithm choice.

### B.2 Matroid Axioms

A matroid (E, I) satisfies:

1. **Hereditary Property**: If X ∈ I and Y ⊆ X, then Y ∈ I
2. **Exchange Property**: If A, B ∈ I and |A| > |B|, then ∃a ∈ A-B such that B ∪ {a} ∈ I
3. **Rank Function**: r: 2^E → ℕ with submodularity, monotonicity, boundedness

### B.3 Implementation

```rust
pub struct MatroidDetector {
    config: MatroidDetectorConfig,
}

impl MatroidDetector {
    pub fn test_exchange_property(&mut self, oracle: &dyn IndependenceOracle)
        -> ExchangeTestResult;

    pub fn test_hereditary_property(&mut self, oracle: &dyn IndependenceOracle)
        -> HereditaryTestResult;

    pub fn detect_matroid_structure(&mut self, oracle: &dyn IndependenceOracle)
        -> Option<MatroidCharacterization>;
}

pub trait IndependenceOracle: Send + Sync {
    fn is_independent(&self, set: &BTreeSet<usize>) -> bool;
    fn ground_set_size(&self) -> usize;
}
```

### B.4 Matroid Types

```rust
pub enum MatroidType {
    Graphic,     // Edge sets forming forests (MST)
    Cographic,   // Dual of graphic
    Uniform,     // U_{r,n}
    Partition,   // Bounded per partition
    Transversal, // Bipartite matching
    Linear,      // Linear independence
    Free,        // All subsets independent
    Unknown,     // Verified but unclassified
    NotMatroid,  // Failed axiom testing
}
```

| Oracle | Description | Example |
|--------|-------------|---------|
| `GraphicMatroidOracle` | Acyclic edge sets (forests) | MST |
| `UniformMatroidOracle` | U_{r,n}: all sets of size ≤ r | Selection |
| `PartitionMatroidOracle` | Bounded elements per partition | Scheduling |

## Appendix C: DreamCoder Wake/Sleep

### C.1 Wake Phase (Exploration)

```rust
pub struct DiscoveryTrace {
    pub trace_id: String,
    pub problem: String,                    // e.g., "MetricTSP"
    pub steps: Vec<StrategyStep>,           // [Relax(Ham), Solve(MST)]
    pub outcome: Option<TraceOutcome>,      // Verified, Refuted, Inconclusive
    pub hypothesis: Option<String>,
}

pub enum StrategyStep {
    Relax { constraint: String },
    Strengthen { constraint: String },
    Combine { a: String, b: String },
    CrossDomain { domain: String },
    CheckMatroid,
    Verify { tier: u8 },
}
```

### C.2 Sleep Phase (Abstraction)

```rust
pub struct MegaFunctor {
    pub name: String,                  // "MST_Bound_Tactic"
    pub pattern: Vec<StrategyStep>,    // [Relax(Ham), Solve(MST)]
    pub success_rate: f64,             // 0.85
    pub applicable_to: Vec<String>,    // ["TSP", "MetricTSP", ...]
}

impl DreamCoderCycle {
    /// Extract common patterns via anti-unification
    pub fn abstraction_sleep(&mut self) -> Vec<MegaFunctor>;

    /// Compress successful traces into reusable tactics
    fn extract_patterns(&self, traces: &[DiscoveryTrace]) -> Vec<MegaFunctor>;
}
```

### C.3 Strategy Library

```rust
pub struct StrategyLibrary {
    functors: Vec<MegaFunctor>,
}

impl StrategyLibrary {
    pub fn suggest_for(&self, problem: &str) -> Vec<&MegaFunctor>;
    pub fn add_functor(&mut self, functor: MegaFunctor);
}
```

## Appendix D: Library of Monsters

### D.1 Monster Structure

```rust
pub struct Monster {
    pub id: String,
    pub graph: MonsterGraph,
    pub provenance: MonsterProvenance,
    pub features: MonsterFeatures,
    pub algorithm_performance: HashMap<String, AlgorithmPerformance>,
}

pub struct MonsterGraph {
    pub nodes: usize,
    pub edges: Vec<(usize, usize, f64)>,  // (from, to, weight)
}

pub struct MonsterFeatures {
    pub is_metric: bool,
    pub is_complete: bool,
    pub density: f64,
    pub weight_variance: f64,
    pub cluster_coefficient: f64,
}
```

### D.2 Monster Breeder

```rust
pub struct MonsterBreeder {
    config: BreederConfig,
}

impl MonsterBreeder {
    /// Generate worst-case instance for an algorithm
    pub fn breed_for_algorithm(&self, algorithm: &str, n: usize) -> Monster;

    /// Generate counter-example to a hypothesis
    pub fn breed_for_hypothesis(&self, hypothesis: &str, n: usize) -> Option<Monster>;
}
```

### D.3 Library Operations

```rust
pub struct LibraryOfMonsters {
    monsters: Vec<Monster>,
    index_by_algorithm: HashMap<String, Vec<usize>>,
}

impl LibraryOfMonsters {
    /// Quick refutation check (Tier 0.5)
    pub fn quick_refutation_check(&self, hypothesis: &str) -> Option<&Monster>;

    /// Add monster with automatic feature extraction
    pub fn add_monster(&mut self, monster: Monster);

    /// Find hardest instances for an algorithm
    pub fn hardest_for(&self, algorithm: &str, n: usize) -> Vec<&Monster>;
}
```

## Appendix E: Problem Decomposer

### E.1 Bound Hypothesis Generation

```rust
pub struct BoundHypothesis {
    pub original_problem: String,      // e.g., "MetricTSP"
    pub relaxed_problem: String,       // e.g., "MST"
    pub bound_type: BoundType,         // Lower or Upper
    pub dropped_constraints: Vec<Constraint>,
    pub statement: String,             // "Opt(MST) ≤ Opt(MetricTSP)"
    pub expected_quality: Option<f64>, // e.g., 0.80 for MST
}

impl ProblemDecomposer {
    pub fn generate_bound_hypotheses(&self, problem: &str) -> Vec<BoundHypothesis>;
    pub fn generate_transitive_hypotheses(&self, problem: &str, depth: usize) -> Vec<BoundHypothesis>;
    pub fn find_polynomial_bounds(&self, problem: &str) -> Vec<BoundHypothesis>;
}
```

### E.2 Combination Discovery (Christofides Pattern)

```rust
pub struct CombinationHypothesis {
    pub target_problem: String,          // "MetricTSP"
    pub component_a: String,             // "MST"
    pub component_b: String,             // "PerfectMatching"
    pub combination_type: CombinationType,
    pub result_name: String,             // "Christofides"
    pub approximation_ratio: Option<f64>, // 1.5
}
```

### E.3 Cross-Domain Navigation

```rust
pub enum MathDomain {
    CombinatorialOptimization,
    GraphTheory,
    Algebra,
    MatroidTheory,
    MetricGeometry,
    Polyhedral,
}

pub struct CrossDomainConnection {
    pub source: String,           // "TSP"
    pub target: String,           // "SymmetricGroup"
    pub target_domain: MathDomain,
    pub connection_type: String,
}
```

## Appendix F: Notation

| Symbol | Meaning |
|--------|---------|
| K(x) | Kolmogorov complexity |
| h(x) | Structure function |
| Aut(S) | Automorphism group |
| F ⊣ G | F is left adjoint to G |
| I(X;Y) | Mutual information |

## Appendix G: Test Coverage

| Test Suite | Description |
|------------|-------------|
| `test_loomlab_matroid.rs` | Matroid detection |
| `test_loomlab_phase3_integration.rs` | DreamCoder + Monsters |
| `test_constraint_algebra.rs` | Constraint algebra |
| `test_decomposer.rs` | Problem decomposer |
| `test_bound_checker.rs` | CEGAR verification |

## Appendix H: Observatory Framework (✅ IMPLEMENTED)

**Status:** ✅ COMPLETE (~9,074 lines)
**Location:** `src/loomlab/observatory/`

The Observatory is the "scientific instrument" for algorithmic discovery - a generic abstraction over problem domains enabling the same exploration infrastructure to work across different optimization problems.

### H.1 Architecture

```
┌────────────────────────────────────────────────────────────────────────┐
│                    COMPLEXITY OBSERVATORY                              │
├────────────────────────────────────────────────────────────────────────┤
│                                                                        │
│  InstanceExplorer                                                      │
│      │                                                                 │
│      ├── Archive<I, S>           (MAP-Elites grid)                    │
│      │      │                                                          │
│      │      └── ArchiveCell      (instance + metadata)                │
│      │                                                                 │
│      ├── AcquisitionStrategy     (exploration guidance)               │
│      │                                                                 │
│      ├── Laboratory<L>           (problem domain trait)               │
│      │                                                                 │
│      └── ResourceGovernor        (heat death detection)               │
│                                                                        │
│  Provenance                                                            │
│      ├── ContentStore            (hash-indexed storage)               │
│      ├── EventLog                (append-only events)                 │
│      └── Replay                  (deterministic replay)               │
│                                                                        │
└────────────────────────────────────────────────────────────────────────┘
```

### H.2 Core Abstractions

#### Laboratory Trait

Defines everything needed to explore a problem domain:

```rust
pub trait Laboratory: Send + Sync {
    type Instance;    // Problem instance (e.g., TSP graph)
    type Solution;    // Solution (e.g., tour)
    type Features: FeatureVector;

    fn name(&self) -> &str;
    fn generate(&self, seed: u64, params: &GenerationParams) -> Self::Instance;
    fn mutate(&self, instance: &Self::Instance, seed: u64) -> Self::Instance;
    fn extract_features(&self, instance: &Self::Instance) -> Self::Features;
    fn solve_exact(&self, instance: &Self::Instance, timeout_ms: u64) -> Option<Self::Solution>;
    fn solve_heuristic(&self, instance: &Self::Instance) -> Self::Solution;
    fn cost(&self, instance: &Self::Instance, solution: &Self::Solution) -> f64;
}
```

#### Instance Explorer (MAP-Elites)

Maintains a diverse archive of problem instances:

```rust
pub struct InstanceExplorer<L: Laboratory> {
    laboratory: L,
    archive: Archive<L::Instance, L::Solution>,
    config: ExplorerConfig,
}

// Interestingness = gap_weight * algorithmic_hardness + structure_weight * structure_ratio
```

#### Resource Governor

Enforces resource limits and detects "thermodynamic heat death":

```rust
pub enum GovernorDecision {
    Continue,
    Checkpoint,
    Redirect { suggestion: String },  // Try different strategy
    Stop(StopReason),
}

pub enum StopReason {
    WallTimeExceeded,
    EvaluationsExceeded,
    StagnationDetected { iterations_without_progress: usize },
    HeatDeathDetected { work_since_progress: usize },  // Key insight!
    UserCancelled,
    Completed,
}
```

### H.3 Structure Hints

```rust
pub enum StructureHint {
    Random, Clustered, Grid, Euclidean, Metric, NonMetric,
    // Algebraic structures
    Lissajous, Sierpinski, Anisotropic, Lattice, Concentric,
}
```

### H.4 Implementation Files

| File | Lines | Purpose |
|------|-------|---------|
| `observatory/mod.rs` | 62 | Module exports |
| `observatory/laboratory.rs` | 276 | Laboratory trait |
| `observatory/governor.rs` | 897 | Resource management |
| `observatory/explorer/mod.rs` | 677 | MAP-Elites explorer |
| `observatory/explorer/archive.rs` | ~400 | Archive data structure |
| `observatory/explorer/stats.rs` | ~200 | Exploration statistics |
| `observatory/explorer/acquisition.rs` | ~300 | Acquisition strategies |
| `observatory/provenance/mod.rs` | ~100 | Provenance module |
| `observatory/provenance/store.rs` | ~300 | Content-addressed store |
| `observatory/provenance/events.rs` | ~150 | Event types |
| `observatory/provenance/log.rs` | ~200 | Event logging |
| `observatory/provenance/replay.rs` | ~300 | Deterministic replay |
| `observatory/tsp/mod.rs` | ~50 | TSP module |
| `observatory/tsp/types.rs` | ~200 | TSP types |
| `observatory/tsp/generators.rs` | ~400 | Instance generators |
| `observatory/tsp/solvers.rs` | ~300 | TSP solvers |
| `observatory/tsp/laboratory.rs` | ~350 | TSPLaboratory impl |

**Total:** ~9,074 lines

### H.5 Usage Example

```rust
use loom::loomlab::observatory::{InstanceExplorer, ExplorerConfig, TSPLaboratory};
use loom::loomlab::observatory::governor::{ResourceGovernor, GovernorConfig};

let lab = TSPLaboratory::new();
let config = ExplorerConfig::default()
    .with_buckets(10)
    .with_max_evaluations(1000);

let mut explorer = InstanceExplorer::new(lab, config, 42);

// Run exploration with governor
let mut governor = ResourceGovernor::new(GovernorConfig::default());
loop {
    match governor.check() {
        GovernorDecision::Continue => {
            explorer.explore(1);
            governor.record_evaluation();
        }
        GovernorDecision::Stop(reason) => {
            println!("Stopping: {}", reason);
            break;
        }
        _ => {}
    }
}

// Get results
let stats = explorer.archive().stats();
println!("Coverage: {:.1}%", stats.coverage * 100.0);
```

---

## Appendix I: Implementation Status Summary

| Component | Status | Lines | Location |
|-----------|--------|-------|----------|
| Controller | ✅ | ~2,000 | `src/loomlab/controller/` |
| Sheaf Infrastructure | ✅ | ~2,000 | `src/loomlab/sheaf/` |
| Observatory | ✅ | ~9,074 | `src/loomlab/observatory/` |
| Confidence Pipeline | ✅ | ~1,500 | `src/loomlab/confidence/` |
| Formal Certification | ✅ | ~1,200 | `src/loomlab/formal/` |
| Verification | ✅ | ~1,500 | `src/loomlab/verification/` |
| DreamCoder | ✅ | ~800 | `src/loomlab/dreamcoder.rs` |
| CEGIS | ✅ | ~600 | `src/loomlab/cegis.rs` |
| Hypothesis DSL | ✅ | ~500 | `src/loomlab/hypothesis.rs` |
| **Total LoomLab** | | **~55,756** | `src/loomlab/` |

---

## Appendix J: Formal Certification

**Status:** ✅ IMPLEMENTED (~3,780 lines)
**Location:** `src/loomlab/formal/`

### J.1 Overview

The formal certification system provides optional formal verification for LoomLab discoveries. It implements Cook's Theory PV translation framework with Bertram's refinements for totalization and tier splitting.

**Key Features:**
1. **Totalized Primitives**: All IMP(PV) operations are total functions (no undefined behavior)
2. **Tier 4a/4b Split**: Instance-level SAT certificates vs. Universal Lean proofs
3. **Conflict Clause Analysis**: Diagnose proof barriers via SAT conflict patterns
4. **Barrier Detection**: Identify known hard problems (PHP, Ramsey, etc.)

### J.2 Architecture

```
┌─────────────────────────────────────────────────────────────────────────┐
│                     FORMAL CERTIFICATION PIPELINE                       │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                         │
│  CertifiableHypothesis                                                  │
│      │                                                                  │
│      ├── Preconditions (formal predicates)                             │
│      ├── Claim (formal statement)                                      │
│      ├── Evidence (from Tiers 1-3)                                     │
│      └── Safety Assumptions (totalization)                             │
│                                                                         │
│  ↓                                                                      │
│                                                                         │
│  CookTranslator (IMP(PV) → CNF)                                        │
│      │                                                                  │
│      ├── SSA Conversion                                                │
│      ├── Verification Condition Generation                             │
│      ├── Propositional Encoding                                        │
│      └── Tseitin CNF Conversion                                        │
│                                                                         │
│  ↓                                                                      │
│                                                                         │
│  Domain Certifiers                                                      │
│      ├── MSTCertifier (spanning tree properties)                       │
│      └── MatroidCertifier (greedy optimality)                          │
│                                                                         │
│  ↓                                                                      │
│                                                                         │
│  ┌─────────────────┬─────────────────┐                                │
│  │   Tier 4a       │   Tier 4b       │                                │
│  │                 │                 │                                │
│  │ Instance SAT    │ Universal Lean  │                                │
│  │ - Specific      │ - For all       │                                │
│  │   input         │   inputs        │                                │
│  │ - DRAT proof    │ - Mathlib       │                                │
│  │ - Fast (<1min)  │ - Slow (hours)  │                                │
│  └─────────────────┴─────────────────┘                                │
│                                                                         │
│  ↓ (on failure)                                                         │
│                                                                         │
│  BarrierDetector                                                        │
│      │                                                                  │
│      ├── ConflictClauseAnalyzer (pattern detection)                    │
│      ├── PHP Pattern Detector                                          │
│      ├── Symmetry Pattern Detector                                     │
│      ├── Exponential Growth Detector                                   │
│      └── BarrierDiagnosis (workarounds)                                │
│                                                                         │
└─────────────────────────────────────────────────────────────────────────┘
```

### J.3 Core Types

#### CertifiableHypothesis

A hypothesis ready for formal certification:

```rust
pub struct CertifiableHypothesis {
    pub id: String,
    pub description: String,
    pub preconditions: Vec<FormalPredicate>,
    pub claim: FormalStatement,
    pub evidence: TierEvidence,
    pub safety_assumptions: Vec<TotalizationAssumption>,
}
```

#### Certification Results (Tier 4a/4b)

```rust
pub enum CertificationResult {
    /// Tier 4a: Instance-level SAT certificate
    CertifiedInstance {
        instance: Instance,
        certificate: SATCertificate,
    },

    /// Tier 4b: Universal Lean4 proof
    CertifiedUniversal {
        lean_proof: Lean4Export,
        verification_status: VerificationStatus,
    },

    /// Reduces to known hard problem (informative!)
    ReducesToHard {
        target: HardProblem,
        reduction: Reduction,
        explanation: String,
    },

    /// Unprovable in current theory
    Unprovable {
        reason: UnprovabilityReason,
        weaker_theory: Option<String>,
    },

    /// Still exploring
    Inconclusive {
        progress: PartialProgress,
        suggestions: Vec<String>,
    },
}
```

### J.4 Totalized Primitives (Bertram Refinement)

All primitive operations are total functions to prevent SAT explosion from encoding undefined behavior:

```rust
pub struct TotalizationAssumption {
    pub primitive: String,           // "div", "sqrt", "log"
    pub undefined_case: String,      // "div(x, 0)"
    pub chosen_value: String,        // "0"
    pub justification: String,
}
```

**Examples:**
- `div(x, 0) = 0` (division by zero)
- `sqrt(-1) = 0` (negative square root)
- `log(0, _) = 0` (logarithm of zero)
- `arr[out_of_bounds] = 0` (array access)

### J.5 Cook's Translation Pipeline

**IMP(PV) → SSA → Verification Conditions → Propositional Formula → CNF**

```rust
pub struct CookTranslator {
    bit_width: u32,  // Integer encoding width (default: 32)
}

impl CookTranslator {
    pub fn translate(&mut self, program: &IMPProgram) -> Vec<CNF> {
        // 1. Convert to SSA form
        let ssa = self.to_ssa(program);

        // 2. Generate verification conditions
        let vcs = self.generate_vcs(&ssa);

        // 3. Convert each VC to CNF
        vcs.iter().map(|vc| vc.to_cnf()).collect()
    }
}
```

**Key Steps:**

1. **SSA Conversion**: Single Static Assignment eliminates variable reuse
2. **VC Generation**: Extract proof obligations from assertions
3. **Bit-Level Encoding**: Encode integers as bit vectors
4. **Tseitin Transformation**: Convert to CNF preserving equisatisfiability

### J.6 Domain-Specific Certifiers

#### MSTCertifier

Certifies Minimum Spanning Tree properties:

```rust
pub struct MSTCertifier {
    config: CertifierConfig,
    translator: CookTranslator,
}

impl MSTCertifier {
    // Generates IMP(PV) program to verify MST weight
    fn mst_weight_program(&self, n: usize) -> IMPProgram;

    // Verifies spanning tree structure (union-find)
    pub fn verify_spanning_tree(&self, n: usize, edges: &[(usize, usize)]) -> bool;
}
```

**Claims Certified:**
- MST weight ≤ TSP tour weight
- MST weight = specific value for instance
- MST is a valid tree (n-1 edges, acyclic, connected)

#### MatroidCertifier

Certifies Matroid-based greedy algorithm properties:

```rust
pub struct MatroidCertifier {
    config: CertifierConfig,
    translator: CookTranslator,
}

impl MatroidCertifier {
    // Generates IMP(PV) program for greedy optimality
    fn greedy_optimal_program(&self, n: usize) -> IMPProgram;

    // Verifies exchange property
    pub fn verify_exchange_property(&self, independent_sets: &[Vec<usize>]) -> bool;
}
```

**Claims Certified:**
- Greedy algorithm is optimal for matroid optimization
- Exchange property holds
- Independence axioms satisfied

### J.7 Barrier Detection and Diagnosis

When certification fails or times out, the system analyzes conflict clauses to identify the *structure* of hardness:

```rust
pub struct BarrierDetector {
    analyzer: ConflictClauseAnalyzer,
}

pub enum ConflictPattern {
    Pigeonhole(PHPPattern),
    Symmetry(SymmetryPattern),
    ExponentialGrowth { growth_rate: f64 },
    ResolutionWidth { max_width_needed: usize },
    Counting { bound: usize },
}

pub enum BarrierType {
    KnownHard(HardProblem),  // PHP, Ramsey, etc.
    Combinatorial,
    ResourceLimit,
    TheoryTooWeak,
    Unknown,
}
```

**Example Diagnosis:**

```
BarrierDiagnosis {
    barrier_type: KnownHard(WeakPHP),
    explanation: "The proof appears to reduce to the Weak Pigeonhole
                  Principle, which is known to require exponential-size
                  proofs in resolution.",
    workarounds: [
        Workaround {
            description: "Use Tier 4a instance certification instead",
            effort: Low,
            success_likelihood: 0.9,
        },
        Workaround {
            description: "Add symmetry breaking constraints",
            effort: Medium,
            success_likelihood: 0.4,
        },
    ],
}
```

### J.8 Lean4 Export (Tier 4b)

For universal proofs, the system exports to Lean4 with Mathlib integration:

```rust
pub struct Lean4Export {
    pub module_name: String,           // "LoomLab.MST.mst_lower_bound"
    pub theorem_statement: String,     // Full Lean4 theorem
    pub proof_term: String,            // "sorry" or actual proof
    pub dependencies: Vec<String>,     // Mathlib imports
}
```

**Example:**

```lean
/-- MST weight is a lower bound on TSP tour weight -/
theorem mst_lower_bound (G : SimpleGraph V) [Fintype V] [DecidableEq V]
    [∀ e, Decidable (e ∈ G.edgeSet)] (w : G.edgeSet → ℕ) :
    MST.weight G w ≤ TSP.tourWeight G w := by
  sorry
```

### J.9 Implementation Files

| File | Lines | Purpose |
|------|-------|---------|
| `formal/mod.rs` | 44 | Module exports and re-exports |
| `formal/types.rs` | 510 | Core types (predicates, hypotheses, results) |
| `formal/certifiers.rs` | 719 | Domain-specific certifiers (MST, Matroid) |
| `formal/translation.rs` | 921 | Cook's translation (IMP → CNF) |
| `formal/imp_pv.rs` | 704 | IMP(PV) language and totalized primitives |
| `formal/barriers.rs` | 882 | Barrier detection and conflict analysis |
| **Total** | **3,780** | |

### J.10 Integration with Confidence Pipeline

The formal certification layer sits atop the confidence pipeline as Tier 4:

```
Tier 1: Random Testing (1,000 samples)
    ↓ [passed]
Tier 2: Bounded Model Checking (n ≤ 100)
    ↓ [verified]
Tier 3: Proof Sketch (lemmas + obligations)
    ↓ [plausible]
Tier 4a: Instance SAT Certificate (specific input)
    ↓ [certified for instance OR]
Tier 4b: Universal Lean Proof (∀ inputs)
    ↓ [formally verified]
```

**Decision Logic:**

```rust
match confidence_tier(hypothesis) {
    0..=2 => return Inconclusive,  // Needs more testing
    3 => {
        // Tier 3 passed - try Tier 4a first
        match certify_instance(hypothesis, example_instance) {
            CertifiedInstance { .. } => return Tier4a,
            Unprovable { .. } | ReducesToHard { .. } => {
                // Informative failure - still valuable!
                return InformativeFailure
            }
        }
    }
    4 => {
        // High confidence - try Tier 4b universal proof
        match certify_universal(hypothesis) {
            CertifiedUniversal { status: Verified, .. } => return Tier4b,
            CertifiedUniversal { status: HasSorry, .. } => {
                // Partial proof - export for human completion
                return PartialProof
            }
        }
    }
}
```

### J.11 Key Design Decisions

1. **Informative Failures**: Reductions to known hard problems are *good* outcomes - they explain *why* proof is hard

2. **Tiered Approach**: Instance certificates (4a) are cheap and often sufficient; universal proofs (4b) are expensive but complete

3. **Totalization**: Making all primitives total avoids SAT explosion from undefined behavior encoding

4. **Barrier Analysis**: When proof fails, understanding *why* guides next steps (try different theory, accept instance certification, etc.)

5. **Lean Export**: Proofs export to Mathlib for independent verification and human refinement

### J.12 Example Workflow

```rust
// 1. Create hypothesis
let mut hypothesis = CertifiableHypothesis::new(
    "mst_lb_001",
    "MST is a lower bound on optimal TSP tour",
    claim,
);

// 2. Add totalization assumptions
hypothesis.add_totalization(
    "div",
    "div(x, 0)",
    "0",
    "Division by zero cannot occur with positive edge weights",
);

// 3. Try instance certification (Tier 4a)
let mut certifier = MSTCertifier::new(config);
let instance = Instance::new("200-city random TSP", 200, data);

match certifier.certify_instance(&hypothesis, &instance) {
    CertificationResult::CertifiedInstance { certificate, .. } => {
        println!("✓ Certified for this instance!");
        println!("  Formula: {} clauses, {} variables",
                 certificate.formula_clauses,
                 certificate.formula_variables);
    }
    CertificationResult::ReducesToHard { target, explanation, .. } => {
        println!("! Reduces to {}: {}", target, explanation);
        // This is informative - we learned something!
    }
    _ => {}
}

// 4. Try universal certification (Tier 4b)
match certifier.certify_universal(&hypothesis) {
    CertificationResult::CertifiedUniversal { lean_proof, .. } => {
        println!("✓ Universal proof generated!");
        println!("  Export to: {}", lean_proof.module_name);
        std::fs::write("mst_lower_bound.lean", lean_proof.theorem_statement)?;
    }
    _ => {}
}
```

---

## Appendix K: Confidence Pipeline

**Status:** ✅ IMPLEMENTED (~4,318 lines)
**Location:** `src/loomlab/confidence/`

The Confidence Pipeline implements a graduated verification architecture that progressively increases confidence in hypotheses through multiple tiers of testing and verification.

### K.1 Architecture Overview

The pipeline follows a "funnel of evidence" approach where each tier passes learned information to the next:

```
┌────────────────────────────────────────────────────────────────────────┐
│                    GRADUATED CONFIDENCE PIPELINE                       │
├────────────────────────────────────────────────────────────────────────┤
│                                                                        │
│  Tier 0: Wild Speculation (just generated hypothesis)                 │
│      │                                                                 │
│      ▼                                                                 │
│  Tier 1: Active Property Testing (Thermodynamic Tester)               │
│      │   • Temperature-based exploration/exploitation                 │
│      │   • Bayesian acquisition functions                             │
│      │   • Robustness monitoring (S-TaLiRo style)                     │
│      │   • Counterexample shrinking                                   │
│      │   Output: boundary_instances, property_biases                  │
│      │                                                                 │
│      ▼                                                                 │
│  Tier 2: SMT Bounded Model Checking                                   │
│      │   • Seeded by Tier 1 boundary instances                        │
│      │   • CEGAR refinement loop                                      │
│      │   • Property constraints from Tier 1                           │
│      │   Output: useful_constraints, verification_bounds              │
│      │                                                                 │
│      ▼                                                                 │
│  Tier 3: Proof Sketch + Literature Match                              │
│      │   • Guided by lower tier evidence                              │
│      │   • Critical invariant identification                          │
│      │   • Suggested proof strategies                                 │
│      │   Output: proof_sketch, literature_matches, confidence         │
│      │                                                                 │
│      ▼                                                                 │
│  Tier 4: Formal Verification (optional, see Appendix I)               │
│                                                                        │
└────────────────────────────────────────────────────────────────────────┘
```

**Key Principle (Jenkins):** Each tier's output is the next tier's input. This creates a funnel where information flows forward, progressively refining and focusing the search space.

### K.2 Core Types and Interfaces

#### Pipeline Orchestration

```rust
pub struct GraduatedConfidencePipeline {
    tier1: ActivePropertyTester,        // Active testing
    tier2: BMCEngine,                   // SMT verification
    tier3: ProofSketchEngine,           // Proof synthesis
    barrier_detector: BarrierDetector,  // Informational
    config: PipelineConfig,
}

pub struct PipelineConfig {
    pub max_tier: u8,                   // Stop at tier
    pub auto_promote: bool,             // Auto-advance on success
    pub enable_tier_flow: bool,         // Jenkins information flow
    pub tier1_config: ActiveTestConfig,
    pub tier2_config: BMCConfig,
}

pub struct TierAccumulator {
    pub tier1_result: Option<ActiveTestResult>,
    pub tier2_result: Option<BMCResult>,
    pub tier3_sketch: Option<ProofSketch>,
    current_tier: u8,
}
```

#### Promotion Evidence

```rust
pub enum PromotionEvidence {
    Tier1 { active_result: ActiveTestResult },
    Tier2 { bmc_result: BMCResult },
    Tier3 { sketch: ProofSketch },
    Counterexample(String),
    NotAvailable,
    AtMaxTier,
}

pub struct PromotionResult {
    pub from_tier: u8,
    pub to_tier: u8,
    pub success: bool,
    pub evidence: PromotionEvidence,
    pub time_ms: u64,
}
```

### K.3 Tier 1: Active Property Testing

**Core Insight:** Testing is an information retrieval problem. Random testing is lazy when we have structural knowledge.

```rust
pub struct ActivePropertyTester {
    pub generator: ActiveInstanceGenerator,      // Learns informative instances
    pub robustness: RobustnessMonitor,           // S-TaLiRo distance-to-failure
    pub acquisition: AcquisitionFunction,        // Bayesian instance selection
    pub shrinker: CounterexampleShrinker,        // QuickCheck-style
    pub temperature: TemperatureSchedule,        // Simulated annealing
}

pub struct ActiveTestResult {
    pub passed: bool,
    pub tests_run: usize,
    pub counterexample: Option<ShrunkCounterexample>,
    pub information_bits: f64,                   // Information gained
    pub boundary_instances: Vec<BoundaryInstance>, // Near-misses
    pub learned_biases: PropertyBiases,          // For Tier 2
}
```

**Key Features:**
- Temperature schedule controls exploration/exploitation balance
- Acquisition functions: Expected Improvement, UCB, Max Entropy, Hybrid
- Robustness monitoring provides gradient information
- Counterexample shrinking produces minimal failing cases

### K.4 Tier 2: SMT Bounded Model Checking

**Core Insight:** BMC provides exhaustive verification for small instances. CEGAR handles spurious counterexamples.

**Jenkins Integration:** Seeded by Tier 1 boundary instances to focus search on likely failure regions.

```rust
pub struct BMCEngine {
    pub config: BMCConfig,
    cegar_state: CEGARState,
    tier1_hints: Option<Tier1Hints>,
}

pub struct Tier1Hints {
    pub boundary_instances: Vec<BoundaryInstance>,
    pub property_biases: PropertyBiases,
    pub stressed_properties: Vec<(Property, f64)>,
    pub information_bits: f64,
}

pub struct BMCResult {
    pub verified: bool,
    pub max_n_checked: usize,
    pub counterexample: Option<ConcreteCounterexample>,
    pub cegar_iterations: usize,
    pub seeding_effective: bool,              // Did Tier 1 hints help?
    pub useful_constraints: Vec<Property>,    // For Tier 3
}
```

**Verification Strategy:**
1. First check Tier 1 boundary instance neighborhoods
2. Add property constraints from learned biases
3. Standard exhaustive search with constraints

### K.5 Tier 3: Proof Sketch Generation

**Core Insight:** Bridge informal reasoning to formal proofs. Match against known results.

**Jenkins Integration:** Informed by boundary instances and property biases from lower tiers.

```rust
pub struct ProofSketchEngine {
    literature: LiteratureIndex,
    vcg: VCGenerator,                    // Verification condition generator
    templates: Vec<ProofTemplate>,
    lower_tier_evidence: Option<LowerTierEvidence>,
}

pub struct LowerTierEvidence {
    pub boundary_instances: Vec<BoundaryInstance>,
    pub critical_properties: Vec<(Property, f64)>,
    pub tier1_info_bits: f64,
    pub bmc_seeding_effective: bool,
    pub bmc_useful_constraints: Vec<Property>,
}

pub struct ProofSketch {
    pub steps: Vec<ProofStep>,
    pub obligations: Vec<ProofObligation>,
    pub literature_matches: Vec<LiteratureMatch>,
    pub confidence: f64,
    pub critical_invariants: Vec<CriticalInvariant>,    // From lower tiers
    pub suggested_strategies: Vec<ProofStrategy>,        // Based on patterns
}
```

**Proof Strategies (Derived from Lower Tiers):**
- **Case Analysis**: When boundary instances cluster by property
- **Induction**: When BMC seeding was effective (structure exists)
- **Known Theorem**: When strong literature match found
- **Contradiction**: When counterexample structure suggests it

### K.6 Barrier Detection (CLO24)

**Core Principle:** Hitting a barrier is interesting data, not a failure. Exploration continues regardless.

```rust
pub enum DiscoveryBarrier {
    PigeonholeEquivalent { explanation: String, reference: String },
    CountingArgument { explanation: String, lower_bound_type: String },
    OpenProblem { name: String, reference: String },
    AlgebrizationBarrier { explanation: String },
    NonRelativizing { explanation: String },
    NaturalProofBarrier { explanation: String },
}

pub struct BarrierDetector {
    pigeonhole_patterns: Vec<PigeonholeReduction>,
    open_problems: Vec<OpenProblemPattern>,
    counting_patterns: Vec<String>,
}
```

**CLO24 Insight:** Many natural lower bound proofs reduce to Weak Pigeonhole Principle, unprovable in bounded arithmetic (PV₁). Detection indicates:
1. Hypothesis is likely TRUE
2. Hard to prove formally
3. Explore alternative verification approaches

### K.7 Implementation Files

| File | Lines | Purpose |
|------|-------|---------|
| `confidence/mod.rs` | 54 | Module exports and re-exports |
| `confidence/pipeline.rs` | 460 | Pipeline orchestration, promotion logic |
| `confidence/tier1_active.rs` | 1,183 | Active property testing (Thermodynamic Tester) |
| `confidence/tier2_bmc.rs` | 773 | SMT bounded model checking with CEGAR |
| `confidence/tier3_sketch.rs` | 786 | Proof sketch generation with literature matching |
| `confidence/barriers.rs` | 395 | Barrier detection (CLO24 patterns) |
| `confidence/types.rs` | 667 | Shared types, ProblemInstance, HypothesisKind |
| **Total** | **~4,318** | |

### K.8 Usage Example

```rust
use loom::loomlab::confidence::{GraduatedConfidencePipeline, PipelineConfig};
use loom::loomlab::Hypothesis;

// Create pipeline with information flow enabled
let mut pipeline = GraduatedConfidencePipeline::new(PipelineConfig {
    max_tier: 3,
    auto_promote: true,
    enable_tier_flow: true,  // Jenkins: pass info between tiers
    ..Default::default()
});

// Run full pipeline
let hypothesis = Hypothesis {
    statement: "For metric TSP, MST cost ≤ TSP cost".to_string(),
    ..Default::default()
};

let result = pipeline.run_full_pipeline(&hypothesis);

println!("Final tier: {}", result.final_tier);
println!("Confidence: {:.2}", result.accumulator.tier3_sketch
    .map(|s| s.confidence)
    .unwrap_or(0.0));

// Check for barriers (informational)
if let Some(barrier) = result.barrier {
    println!("Barrier detected: {}", barrier.summary());
}
```

### K.9 Key Innovations

1. **Information Flow (Jenkins):** Each tier's discoveries seed the next tier's search
2. **Thermodynamic Testing:** Temperature-based exploration with acquisition functions
3. **Robustness Monitoring:** S-TaLiRo-style distance-to-failure metrics
4. **CEGAR Integration:** Spurious counterexample elimination
5. **Literature Matching:** Semantic search over known results
6. **Barrier Detection:** CLO24 pigeonhole reduction patterns
7. **Graceful Degradation:** Partial results at each tier useful even if later tiers fail

### K.10 Integration with LoomLab

The Confidence Pipeline integrates with other LoomLab components:

- **Controller:** Decides when to engage confidence verification
- **DreamCoder:** Uses confidence results to filter hypotheses worth abstracting
- **Observatory:** Confidence metrics inform archive interestingness scores
- **Formal Certification:** Tier 3 proof sketches export to Lean (Appendix J)

---

## Appendix L: Hypothesis DSL

**Status:** ✅ IMPLEMENTED (~1,454 lines)
**Location:** `src/loomlab/hypothesis.rs`

### L.1 Overview

The Hypothesis DSL provides a compositional system for generating, naming, and testing structured claims about algorithm performance. Hypotheses are executable specifications that can be falsified or verified with concrete evidence.

**Core Principles:**
1. Compositional generation from atomic components
2. Compact shorthand notation for human readability
3. Actual testing against real algorithm executions
4. Falsifiability with concrete counterexamples

### L.2 Grammar

The hypothesis language follows a simple compositional grammar:

```
Hypothesis := Claim "@" Context
Claim := AlgoExpr Predicate Bound | AlgoExpr Predicate AlgoExpr
AlgoExpr := Algo | Algo "+" Algo | Algo "→" Algo
Bound := Number "×" Reference | Number
```

**Components:**
- **AlgoExpr**: Algorithm expressions (single or composed)
- **Predicate**: Comparison operators (≤, <, ≥, >, =)
- **Bound**: Performance bounds (e.g., 1.5×OPT)
- **Context**: Instance constraints (Metric, Euclidean, etc.)

### L.3 Example Hypotheses

```
CH≤1.5×OPT@M    Christofides ≤ 1.5 × OPT on metric instances
NN+2O<NN@E      NN+2opt beats NN on Euclidean instances
SP<CH@E         Spectral beats Christofides on Euclidean instances
GR≤2×OPT@M      Greedy ≤ 2 × OPT on metric instances
NN≤3×OPT@*      NearestNeighbor ≤ 3 × OPT on all instances
```

### L.4 Algorithm Codes

Short codes for algorithm notation:

| Code | Algorithm | Description |
|------|-----------|-------------|
| NN | NearestNeighbor | Start at city 0, always visit nearest unvisited |
| CH | Christofides | MST + minimum matching + shortcuts |
| SP | Spectral | Fiedler vector-based ordering |
| 2O | TwoOpt | Local search improvement |
| GR | Greedy | Add shortest edges greedily |
| LK | LinKernighan | Advanced local search |
| RD | Random | Random tour |
| BF | BruteForce | Optimal for small instances |
| MST | MST | Minimum spanning tree weight |

### L.5 Algorithm Composition

Algorithms can be composed in three ways:

```rust
pub enum AlgoExpr {
    Single(Algorithm),                              // NN
    Sequence(Box<AlgoExpr>, Box<AlgoExpr>),        // NN→CH (unused)
    Parallel(Box<AlgoExpr>, Box<AlgoExpr>),        // NN|CH
    Refine(Box<AlgoExpr>, Box<AlgoExpr>),          // NN+2O
}
```

**Examples:**
- `NN+2O` - Refinement: Run NN, then improve with 2-opt
- `CH|GR` - Parallel: Run both, take best result
- `NN→LK` - Sequence: Use NN result as input to LK

### L.6 Predicates

```rust
pub enum Predicate {
    LessOrEqual,    // ≤
    LessThan,       // <
    GreaterOrEqual, // ≥
    GreaterThan,    // >
    Equal,          // =
}
```

Predicates use epsilon-based floating point comparison (ε = 1e-9) to handle numerical precision.

### L.7 Bounds and References

Performance bounds can reference various baselines:

```rust
pub enum Reference {
    Optimal,                  // OPT (brute force)
    MSTWeight,               // MST lower bound
    AlgoResult(AlgoExpr),    // Result of another algorithm
    Constant(f64),           // Fixed value
    LogN,                    // log(n) function
    SqrtN,                   // √n function
    N,                       // n (instance size)
}
```

**Bound Construction:**
```rust
pub struct Bound {
    pub multiplier: f64,
    pub reference: Reference,
}

// Examples:
Bound::times_optimal(1.5)  // 1.5×OPT
Bound::new(2.0, Reference::MSTWeight)  // 2×MST
```

### L.8 Instance Contexts

Hypotheses are scoped to specific instance types:

```rust
pub struct Context {
    pub requires_metric: bool,      // Triangle inequality
    pub requires_euclidean: bool,   // 2D Euclidean distances
    pub requires_symmetric: bool,   // d(i,j) = d(j,i)
}
```

**Context Codes:**
- `E` - Euclidean (implies metric and symmetric)
- `M` - Metric (triangle inequality)
- `S` - Symmetric
- `*` - General (no constraints)

### L.9 Hypothesis Testing

The `HypothesisTester` executes algorithms and verifies claims:

```rust
pub struct HypothesisTester {
    result_cache: HashMap<(Algorithm, u64), f64>,
}

pub struct HypothesisTestResult {
    pub hypothesis: Hypothesis,
    pub passed: bool,
    pub left_value: f64,      // Actual algorithm result
    pub right_value: f64,     // Bound value
    pub instance_size: usize,
    pub instance_seed: u64,
}
```

**Testing Process:**
1. Check if instance satisfies context requirements
2. Execute subject algorithm on instance
3. Compute RHS value (bound or comparison)
4. Apply predicate to verify claim
5. Return result with counterexample data if failed

### L.10 Hypothesis Generation

The `HypothesisGenerator` creates testable claims compositionally:

```rust
pub struct HypothesisGenerator {
    next_id: u64,
}

impl HypothesisGenerator {
    /// Generate approximation ratio hypotheses
    pub fn ratio_hypotheses(&mut self, algo: Algorithm, context: Context)
        -> Vec<Hypothesis>;

    /// Generate comparison hypotheses between algorithms
    pub fn comparison_hypotheses(&mut self, algo_a: Algorithm, algo_b: Algorithm,
        context: Context) -> Vec<Hypothesis>;

    /// Generate refinement hypotheses (A + refiner < A)
    pub fn refinement_hypotheses(&mut self, base: Algorithm, refiner: Algorithm,
        context: Context) -> Vec<Hypothesis>;

    /// Generate diverse hypothesis set for exploration
    pub fn generate_tsp_hypotheses(&mut self, context: Context) -> Vec<Hypothesis>;
}
```

**Generation Strategy:**
- **Conservative bounds** based on empirical calibration
- **Falsifiable claims** only (filters out tautologies)
- **Aggressive hypotheses** included to discover counterexamples
- **Unique IDs** assigned to all generated hypotheses

### L.11 Empirical Calibration

Hypothesis bounds are calibrated from discovery runs:

```rust
let ratios = match algo {
    Algorithm::Christofides => vec![1.3, 1.4, 1.5, 1.6, 2.0],  // 1.5× proven
    Algorithm::NearestNeighbor => vec![2.0, 2.5, 3.0, 4.0],    // No guarantee
    Algorithm::Spectral => vec![1.8, 2.0, 2.5, 3.0],           // Needs loose bounds
    Algorithm::Greedy => vec![2.0, 2.5, 3.0],
    _ => vec![2.0, 2.5, 3.0],
};
```

**Rationale:**
- Initial tight bounds (e.g., SP≤1.1×OPT) were refuted 3000+ times
- Empirical data guides realistic bound selection
- Prevents wasting cycles on obviously false claims

### L.12 Falsifiability Detection

Some hypotheses are mathematical tautologies:

```rust
impl Hypothesis {
    pub fn is_falsifiable(&self) -> bool {
        match &self.rhs {
            ClaimRHS::Bound(b) => {
                // MST ≤ 1×OPT is a tautology for metric
                if matches!(self.subject, AlgoExpr::Single(Algorithm::MST))
                    && matches!(b.reference, Reference::Optimal)
                    && b.multiplier >= 1.0
                    && self.context.requires_metric {
                    return false;  // Not falsifiable
                }
                true  // Most bounds are falsifiable
            }
            ClaimRHS::Comparison(_) => true,  // Comparisons almost always falsifiable
        }
    }
}
```

### L.13 Integration with Discovery

Hypotheses drive the TSP discovery process:

1. **Generation:** Create diverse hypothesis set for instance context
2. **Testing:** Execute algorithms on instances, check claims
3. **Falsification:** Record counterexamples with full provenance
4. **Verification:** Track which hypotheses survive testing
5. **Refinement:** Adjust bounds based on empirical results
6. **Crystallization:** Proven hypotheses become algorithm guarantees

**Example Discovery Flow:**
```rust
let mut gen = HypothesisGenerator::new();
let hypotheses = gen.generate_for_instance(is_metric, is_euclidean, is_symmetric);

let mut tester = HypothesisTester::new();
let instance = TSPInstance::random_euclidean(20, seed);

for hyp in &hypotheses {
    let result = tester.test_hypothesis(hyp, &instance);
    if !result.passed {
        println!("COUNTEREXAMPLE: {}", result.describe());
        // Save to monster library
    }
}
```

### L.14 Key Types

```rust
pub struct Hypothesis {
    pub subject: AlgoExpr,          // Algorithm being claimed about
    pub predicate: Predicate,       // Comparison operator
    pub rhs: ClaimRHS,             // Bound or comparison
    pub context: Context,           // Instance requirements
    pub id: u64,                    // Unique identifier
}

pub enum ClaimRHS {
    Bound(Bound),                   // ≤ 1.5×OPT
    Comparison(AlgoExpr),           // < CH
}

pub struct TSPInstance {
    pub distances: Vec<Vec<f64>>,
    pub n: usize,
    pub is_metric: bool,
    pub is_euclidean: bool,
    pub is_symmetric: bool,
    pub seed: u64,
}
```

### L.15 Algorithm Implementations

The tester includes reference implementations:

- **NearestNeighbor:** O(n²) greedy construction
- **Christofides:** MST doubling + 2-opt improvement
- **Spectral:** Fiedler vector ordering via power iteration
- **TwoOpt:** Edge swap local search with caching
- **Greedy:** Edge-based greedy with cycle detection
- **BruteForce:** Permutation enumeration (n ≤ 10 only)
- **MST:** Prim's algorithm for lower bound

### L.16 Performance Optimizations

```rust
pub struct HypothesisTester {
    result_cache: HashMap<(Algorithm, u64), f64>,  // Memoization
}
```

**Optimizations:**
- Result caching by (algorithm, seed) pairs
- Early termination on bound violations
- Adaptive iteration limits (2-opt: max 100 iterations)
- Timeout protection for expensive algorithms

### L.17 Output Format

Test results are human-readable:

```
CH≤1.5×OPT@M PASSED: 42.350 ≤ 43.120
SP<CH@E FAILED: 45.200 < 42.350 (counterexample at n=20, seed=12345)
NN+2O<NN@M PASSED: 38.900 ≤ 45.600
```

### L.18 Future Extensions

Potential enhancements to the hypothesis system:

1. **Parameterized bounds:** `CH≤(1+ε)×OPT@M` with ε parameter
2. **Probabilistic claims:** `NN≤2×OPT@E with 95% confidence`
3. **Asymptotic bounds:** `SP≤O(log n)×OPT@M`
4. **Conditional hypotheses:** `IF symmetric THEN CH<GR@M`
5. **Multi-instance claims:** `∀I₁,I₂: CH(I₁)+CH(I₂) ≤ CH(I₁∪I₂)@M`

### L.19 Implementation Statistics

**File:** `src/loomlab/hypothesis.rs` (~1,454 lines)

| Component | Lines | Description |
|-----------|-------|-------------|
| Algorithm enum | ~90 | Algorithm types and codes |
| AlgoExpr | ~140 | Algorithm composition |
| Predicate | ~180 | Comparison operators |
| Bound/Reference | ~220 | Performance bounds |
| Context | ~100 | Instance constraints |
| Hypothesis | ~420 | Core hypothesis type |
| HypothesisGenerator | ~160 | Compositional generation |
| HypothesisTester | ~660 | Algorithm execution + testing |
| Tests | ~90 | Unit tests |

**Test Coverage:**
- Shorthand notation generation
- Comparison hypotheses
- Refinement hypotheses
- Falsifiability detection
- Predicate evaluation
- ID uniqueness
- Generator correctness

---

## 14. ViewCoordinator Architecture

The ViewCoordinator manages four synchronized views of the search space, each providing different algorithmic affordances.

### 14.1 The Four Views

| View | Carrier | Operations | Algorithmic Affordance |
|------|---------|------------|------------------------|
| **Lattice** | 2^Edges | meet, join, complement | Constraint propagation, CDCL |
| **Permutation** | S_n | compose, invert, cycle | Local search, 2-opt, Or-opt |
| **Matroid** | Independent sets | rank, closure, circuits | Greedy algorithms, exchange |
| **Braid** | B_n | σ_i, σ_i^{-1} | Crossing-based search traces |

### 14.2 Functors Between Views

```
Lattice ←→ Permutation: Edge set ↔ Tour encoding
Permutation → Matroid: Tour → Independent edge set
Braid → Permutation: Braid word → Permutation (forgetful)
Lattice → Matroid: Edge set → Graphic matroid restriction
```

**Key Insight:** `Solve ⊣ Forget` adjunction. When the left adjoint (solver in simple view) gives the same answer as full view, divide-and-conquer is valid.

### 14.3 Relation Algebra Integration

The ViewCoordinator uses relation algebra for view synchronization:

```loom
// Propagation as relation composition
relation propagate : View -> View -> EdgeState -> EdgeState
    = \src tgt state. compose(functor(src, tgt), state)
```

### 14.4 Implementation

**Files:**
- `src/loomlab/dominator/view_coordinator.rs` - Core ViewCoordinator
- `src/loomlab/dominator/vc_orchestrator.rs` - Orchestration logic

---

## 15. Exsolvent Number System

The Exsolvent number system replaces floating-point with exact continued fraction arithmetic for belief states.

### 15.1 Core Insight

From Adrian Cox's "Exsolvent Mathematics":
> "Exsolvent Numbers represent obstructions themselves - mathematical objects that encode *why* something resists solution."

### 15.2 Continued Fraction Representation

Values in (0, 1) are represented as lazy CF streams:
```
x = 1/(a₁ + 1/(a₂ + 1/(a₃ + ...))) = [0; a₁, a₂, a₃, ...]
```

**Why (0, 1) open interval:**
- Exclude 0: "No edge" is still recoverable with new information
- Exclude 1: "Certain edge" leaves room for refinement

### 15.3 Gosper's Homographic Transform

Arithmetic on CFs performed lazily via matrix operations:

```
z = (a·x + b) / (c·x + d)
```

The algorithm ingests CF coefficients until output is determined, then egests.

### 15.4 Bi-Homographic Transform

For combining two beliefs (e.g., `Belief_A + Belief_B`), uses 8-parameter Gosper loop:

```loom
relation bihomographic : Exsolvent -> Exsolvent ->
    (Int, Int, Int, Int, Int, Int, Int, Int) -> Exsolvent
```

### 15.5 GF(256) for Syzygy Context

Syzygy constraint context uses Galois Field arithmetic:
- Exactness (no floating-point drift)
- Weighted constraint combination
- Reed-Solomon error correction potential

**File:** `stdlib/loomlab/math/gf256.loom`

### 15.6 Implementation

**Files:**
- `src/loomlab/exsolvent.rs` - Core Exsolvent type
- `src/loomlab/exsolvent_ffi.rs` - FFI bridge
- `stdlib/loomlab/math/exsolvent.loom` - Loom interface

---

## 16. Scientist Sidecar

The Scientist is a sidecar module that observes the ecosystem and triggers interventions when search stagnates.

### 16.1 Architecture

```
┌─────────────────────────────────────────────────┐
│                  Controller                      │
│  (Hot Loop: Propagate, Spawn, Prune)            │
└────────────────────┬────────────────────────────┘
                     │ tick()
                     ▼
┌─────────────────────────────────────────────────┐
│                  Ecosystem                       │
│  (Population of TrackedSolutions)               │
└────────────────────┬────────────────────────────┘
                     │ observe()
                     ▼
┌─────────────────────────────────────────────────┐
│                  Scientist                       │
│  ┌─────────────┐  ┌─────────────┐               │
│  │GiniMonitor  │  │GreedoidRep  │               │
│  │(Entropy)    │  │(Constraint) │               │
│  └─────────────┘  └─────────────┘               │
│                                                  │
│  Interventions:                                  │
│  - Chiral Injection (break symmetry)            │
│  - Mode Switch (Greedy → Exploratory)           │
│  - Greedoid Repair                              │
│  - Batch Repair                                 │
└─────────────────────────────────────────────────┘
```

### 16.2 Gini Monitor

Detects stagnation via Gini impurity on belief distribution:

```
Gini(p) = (2p - 1)²
```

- At p=0.5 (uncertainty): contribution = 0
- At p=0 or p=1 (certainty): contribution = 1

### 16.3 Greedoid Framework

**Greedoids** = Physics layer (structural feasibility)

Two matroids for TSP:
- **DegreeMatroid:** Each vertex has degree ≤ 2
- **GraphicMatroid:** No subcycles (via Union-Find)

```rust
pub trait IndependenceSystem {
    fn is_independent(&self, elements: &[Self::Element]) -> bool;
    fn find_circuit(&self, elements: &[Self::Element], witness: Self::Element) -> Vec<Self::Element>;
}
```

### 16.4 Setoid Framework

**Setoids** = Logic layer (constraint clustering)

```rust
pub struct ConstraintSyndrome {
    pub violations: Vec<usize>,  // Canonical fingerprint
}

pub trait Setoid {
    fn syndrome(&self) -> ConstraintSyndrome;
    fn is_equivalent(&self, other: &Self) -> bool;
}
```

Solutions with the same syndrome can be batch-repaired.

### 16.5 Intervention Types

```rust
pub enum Intervention {
    ChiralInjection { count: usize },
    ModeSwitch { new_mode: ExplorationMode },
    GreedoidRepair { solution_id: u64, edges_to_remove: Vec<(usize, usize)> },
    BatchRepair { solution_ids: Vec<u64>, syndrome_weight: usize },
    None,
}
```

### 16.6 Implementation

**Files:**
- `src/loomlab/scientist/mod.rs` - Core Scientist
- `src/loomlab/scientist/gini_monitor.rs` - Entropy detection
- `src/loomlab/spikes/greedoid.rs` - Independence systems
- `src/loomlab/spikes/setoid.rs` - Constraint syndromes
- `src/loomlab/spikes/integration.rs` - Repair strategies

---

## 17. Universal Algebraic Engine

The Universal Algebraic Engine provides domain-agnostic optimization through the `OptimizationDomain` trait, enabling the same algorithmic infrastructure to solve TSP, SAT, graph coloring, and other combinatorial problems.

### 17.1 OptimizationDomain Trait

The core abstraction that unifies all optimization problems:

```rust
pub trait OptimizationDomain: Clone + Send + Sync {
    type Element: Clone + Eq + Hash + Send + Sync;
    type Constraint: Clone + Send + Sync;
    type Solution: Clone + Send + Sync;

    // Core operations
    fn elements(&self) -> Vec<Self::Element>;
    fn constraints(&self) -> Vec<Self::Constraint>;
    fn is_feasible(&self, selection: &[Self::Element]) -> bool;
    fn evaluate(&self, solution: &Self::Solution) -> f64;

    // State management
    fn initial_state(&self) -> EdgeState<Self::Element>;
    fn apply_decision(&self, state: &EdgeState<Self::Element>,
                      element: &Self::Element, selected: bool)
                      -> EdgeState<Self::Element>;

    // Propagation (constraint-specific)
    fn propagate(&self, state: &EdgeState<Self::Element>)
                 -> PropagationResult<Self::Element>;

    // Conflict analysis
    fn analyze_conflict(&self, state: &EdgeState<Self::Element>)
                        -> ConflictClause<Self::Element>;
}
```

### 17.2 Three-State Model

All elements exist in one of three states:

```rust
pub enum ElementState {
    Selected,   // Element is in the solution
    Unselected, // Element is not in solution but available
    Removed,    // Element is permanently excluded
}

pub struct EdgeState<E: Clone + Eq + Hash> {
    pub states: HashMap<E, ElementState>,
    pub decision_level: u32,
    pub trail: Vec<Decision<E>>,
}
```

**Key Insight:** The three-state model enables:
- **Constraint propagation:** Removed elements never reconsidered
- **Backtracking:** Restore to previous decision level
- **CDCL:** Learn from conflicts to prune search space

### 17.3 CDCL Integration

Conflict-Driven Clause Learning adapted from SAT solving:

```rust
pub struct CDCLEngine<D: OptimizationDomain> {
    domain: D,
    learned_clauses: Vec<ConflictClause<D::Element>>,
    vsids_scores: HashMap<D::Element, f64>,
}

impl<D: OptimizationDomain> CDCLEngine<D> {
    /// Analyze conflict and learn clause
    pub fn analyze_conflict(&mut self, state: &EdgeState<D::Element>)
        -> (ConflictClause<D::Element>, u32) {
        // 1-UIP: Find first unique implication point
        let clause = self.first_uip(state);
        let backtrack_level = self.compute_backtrack_level(&clause);
        (clause, backtrack_level)
    }

    /// VSIDS-style variable scoring
    pub fn bump_activity(&mut self, elements: &[D::Element]) {
        for e in elements {
            *self.vsids_scores.entry(e.clone()).or_insert(0.0) += 1.0;
        }
        self.decay_all(0.95);
    }
}
```

### 17.4 Domain Implementations

**TSP Domain:**
```rust
impl OptimizationDomain for TSPDomain {
    type Element = (usize, usize);  // Edge
    type Constraint = TSPConstraint;
    type Solution = Vec<usize>;     // Tour as city sequence

    fn propagate(&self, state: &EdgeState<Self::Element>)
        -> PropagationResult<Self::Element> {
        // Degree saturation: if vertex has 2 selected edges, remove others
        // Triangle inequality: prune dominated edges
        // Subtour elimination: detect and prevent small cycles
    }
}
```

**SAT Domain:**
```rust
impl OptimizationDomain for SATDomain {
    type Element = Literal;
    type Constraint = Clause;
    type Solution = Assignment;

    fn propagate(&self, state: &EdgeState<Self::Element>)
        -> PropagationResult<Self::Element> {
        // Unit propagation
        // Pure literal elimination
    }
}
```

### 17.5 Implementation Files

| File | Purpose |
|------|---------|
| `src/loomlab/dominator/domain.rs` | OptimizationDomain trait |
| `src/loomlab/dominator/tsp_domain.rs` | TSP implementation |
| `src/loomlab/dominator/cdcl.rs` | CDCL engine |
| `src/loomlab/dominator/three_state.rs` | EdgeState management |

---

## 18. Algebraic Engines

Three specialized engines provide different algebraic perspectives on optimization problems.

### 18.1 Tropical Engine

Uses the tropical semiring (min, +) to detect cost barriers:

```
Tropical semiring: (ℝ ∪ {∞}, min, +, ∞, 0)
- Addition: a ⊕ b = min(a, b)
- Multiplication: a ⊙ b = a + b
- Zero: ∞ (identity for min)
- One: 0 (identity for +)
```

**Application to TSP:**
```rust
pub struct TropicalEngine {
    distance_matrix: TropicalMatrix,
}

impl TropicalEngine {
    /// Compute tropical eigenvalue (cycle mean)
    pub fn spectral_radius(&self) -> f64 {
        // Maximum cycle mean = lower bound on optimal tour
        self.distance_matrix.max_cycle_mean()
    }

    /// Detect bottleneck edges
    pub fn critical_edges(&self) -> Vec<(usize, usize)> {
        // Edges that participate in all near-optimal solutions
    }
}
```

**Key Insight:** Tropical geometry reveals the "skeleton" of the optimization landscape.

### 18.2 Cluster Algebra Engine

Uses Fomin-Zelevinsky cluster mutations for structured algorithm evolution:

```rust
pub struct ClusterEngine {
    seeds: Vec<ClusterSeed>,
    exchange_graph: Graph,
}

pub struct ClusterSeed {
    pub cluster_variables: Vec<Rational>,
    pub exchange_matrix: Matrix<i32>,
}

impl ClusterEngine {
    /// Mutate seed at index k
    pub fn mutate(&mut self, seed: &ClusterSeed, k: usize) -> ClusterSeed {
        // Exchange relation:
        // x'_k = (∏_{b_ik > 0} x_i^{b_ik} + ∏_{b_ik < 0} x_i^{-b_ik}) / x_k
    }

    /// Explore cluster algebra structure
    pub fn explore(&mut self, depth: usize) -> Vec<ClusterSeed> {
        // BFS through exchange graph
    }
}
```

**Application:** Cluster mutations correspond to local search moves. The Laurent phenomenon (all cluster variables are Laurent polynomials) ensures we never leave the "algebraic" search space.

### 18.3 Spectral Engine

Uses Mayer-Vietoris spectral sequences for topological parallelism:

```rust
pub struct SpectralEngine {
    simplicial_complex: SimplicialComplex,
    filtration: Vec<f64>,
}

impl SpectralEngine {
    /// Decompose problem via Mayer-Vietoris
    pub fn decompose(&self, overlap: usize) -> Vec<Subproblem> {
        // Split complex into overlapping pieces
        // Each piece can be solved independently
        // Glue via Mayer-Vietoris exact sequence
    }

    /// Compute persistent homology
    pub fn persistence_diagram(&self) -> PersistenceDiagram {
        // Betti numbers across filtration values
    }
}
```

**Key Insight:** When homology "persists" across filtration levels, the corresponding structure is robust and can be exploited algorithmically.

### 18.4 Implementation Files

| File | Purpose |
|------|---------|
| `src/loomlab/algebra/tropical.rs` | Tropical semiring operations |
| `src/loomlab/algebra/cluster.rs` | Cluster algebra mutations |
| `src/loomlab/algebra/spectral.rs` | Spectral sequence decomposition |

---

## 19. Syzygy-CDCL Bridge

The Syzygy-CDCL bridge connects algebraic geometry (syzygies) with SAT-style conflict learning.

### 19.1 Core Insight

**Theorem:** Conflict clauses in CDCL correspond to first syzygies of the constraint ideal.

```
Constraint ideal I = ⟨c₁, ..., cₘ⟩ ⊂ k[x₁, ..., xₙ]
Syzygy = relation (s₁, ..., sₘ) such that Σ sᵢ · cᵢ = 0

When CDCL learns clause C from conflict:
  C corresponds to a syzygy of the violated constraints
```

### 19.2 Algebraic Conflict Analysis

```rust
pub struct SyzygyCDCL<D: OptimizationDomain> {
    domain: D,
    syzygy_module: SyzygyModule,
    conflict_ideal: Ideal,
}

impl<D: OptimizationDomain> SyzygyCDCL<D> {
    /// Compute syzygy from conflict
    pub fn conflict_to_syzygy(&self, conflict: &Conflict)
        -> Syzygy {
        // Translate constraint violations to polynomial equations
        // Compute syzygy via Buchberger's algorithm
    }

    /// Generalize learned clause via syzygy
    pub fn generalize(&self, clause: ConflictClause)
        -> Vec<ConflictClause> {
        // Syzygy reveals which variables are "interchangeable"
        // Generate family of related clauses
    }
}
```

### 19.3 Stanley-Reisner Bridge

Connects simplicial complexes to polynomial ideals:

```rust
/// Stanley-Reisner ideal of a simplicial complex
pub fn stanley_reisner_ideal(complex: &SimplicialComplex) -> Ideal {
    // For each non-face F of the complex:
    //   Add monomial ∏_{v ∈ F} x_v to the ideal
    let mut generators = Vec::new();
    for non_face in complex.non_faces() {
        let monomial = non_face.iter()
            .map(|&v| Variable(v))
            .product();
        generators.push(monomial);
    }
    Ideal::from_generators(generators)
}
```

**Key Properties:**
- **Cohen-Macaulay:** Complex is Cohen-Macaulay iff ring is Cohen-Macaulay
- **Shellability:** Shellable complexes have linear resolutions
- **Koszul:** Koszul algebras enable fast cohomology computation

### 19.4 Cohen-Macaulay Detection Hierarchy

```
VertexDecomposable ⇒ Shellable ⇒ Cohen-Macaulay ⇒ Buchsbaum
       ↓                ↓              ↓
    Linear         Polynomial     Static decomp
   resolution      time check     guaranteed
```

```rust
pub enum CMProperty {
    VertexDecomposable,  // Strongest, checkable in poly time
    Shellable,           // Shelling order exists
    CohenMacaulay,       // depth = dimension
    Buchsbaum,           // Weakest, still useful
    None,
}

impl SimplicialComplex {
    pub fn cm_property(&self) -> CMProperty {
        if self.is_vertex_decomposable() {
            CMProperty::VertexDecomposable
        } else if self.is_shellable() {
            CMProperty::Shellable
        } else if self.is_cohen_macaulay() {
            CMProperty::CohenMacaulay
        } else if self.is_buchsbaum() {
            CMProperty::Buchsbaum
        } else {
            CMProperty::None
        }
    }
}
```

### 19.5 Koszul Transform

Fast cohomology computation for Koszul algebras:

```rust
pub struct KoszulDual {
    original: QuadraticAlgebra,
    dual: QuadraticAlgebra,
}

impl KoszulDual {
    /// Check if algebra is Koszul
    pub fn is_koszul(&self) -> bool {
        // A is Koszul iff Ext^i_A(k, k) is concentrated in degree i
        self.check_ext_concentration()
    }

    /// Fast cohomology via linear resolution
    pub fn cohomology(&self, degree: usize) -> Vec<Cocycle> {
        // O(n) instead of O(n³) for Koszul algebras
        self.linear_resolution_cohomology(degree)
    }
}
```

### 19.6 Implementation Files

| File | Purpose |
|------|---------|
| `src/loomlab/syzygy/mod.rs` | Syzygy computation |
| `src/loomlab/syzygy/mining.rs` | Syzygy mining |
| `src/loomlab/syzygy/strategy.rs` | Syzygy strategy |
| `src/loomlab/syzygy/context.rs` | Syzygy context |
| `src/loomlab/algebra/syzygy_cdcl_ffi.rs` | CDCL-syzygy translation (FFI) |
| `src/loomlab/algebra/stanley_reisner_ffi.rs` | Simplicial-polynomial bridge (FFI) |
| `src/loomlab/algebra/cohen_macaulay_ffi.rs` | CM property detection (FFI) |
| ~~`src/loomlab/syzygy/koszul.rs`~~ | *Planned: Koszul dual and fast cohomology* |

---

## 20. Structural Induction Framework

The Structural Induction framework provides well-founded orders for recursive reasoning over Loom structures.

### 20.1 The Inductive Trait

```loom
contract Inductive(A : Carrier) {
    // Well-founded order
    relation less_than : A -> A -> Bool

    // Base case identification
    fn is_base : A -> Bool

    // Recursive decomposition
    fn decompose : A -> List(A)

    // Laws
    law well_founded: forall chain: List(A).
        is_descending(chain) => is_finite(chain)

    law decompose_smaller: forall a: A.
        not(is_base(a)) =>
            all(decompose(a), |b| less_than(b, a))
}
```

### 20.2 Standard Induction Schemes

**Natural Number Induction:**
```loom
structure NatInductive implements Inductive(Nat) {
    less_than = \m n. m < n
    is_base = \n. n == 0
    decompose = \n. if n == 0 then [] else [n - 1]
}
```

**List Induction:**
```loom
structure ListInductive(A) implements Inductive(List(A)) {
    less_than = \xs ys. length(xs) < length(ys)
    is_base = \xs. is_empty(xs)
    decompose = \xs. if is_empty(xs) then [] else [tail(xs)]
}
```

**Tree Induction:**
```loom
structure TreeInductive(A) implements Inductive(Tree(A)) {
    less_than = \s t. size(s) < size(t)
    is_base = \t. is_leaf(t)
    decompose = \t. children(t)
}
```

### 20.3 Induction Principle

The framework generates induction principles automatically:

```loom
fn induction_principle(I: Inductive(A), P: A -> Bool) -> (A -> Bool) {
    // Base case: P holds for all base elements
    // Inductive case: if P holds for decompose(a), then P holds for a
    // Conclusion: P holds for all a

    \a.
        if is_base(a) then
            P(a)  // Must prove base case
        else
            all(decompose(a), P) => P(a)  // Inductive step
}
```

### 20.4 Recursive Commutator

For functions `f, g : A -> A` where `A` is Inductive:

```loom
// Commutator measures how much f and g fail to commute
fn commutator(f: A -> A, g: A -> A, a: A) -> A {
    // [f, g](a) = f(g(a)) - g(f(a))  (in appropriate sense)
}

// Recursive commutator tracks commutation through induction
fn recursive_commutator(f: A -> A, g: A -> A, depth: Nat) -> (A -> A) {
    if depth == 0 then
        commutator(f, g, _)
    else
        commutator(recursive_commutator(f, g, depth - 1), f, _)
}
```

**Application:** In optimization, the recursive commutator measures how "non-greedy" a sequence of decisions is.

### 20.5 Implementation

**Files:**
- `stdlib/loomlab/induction.loom` - Inductive trait and standard instances
- `src/loomlab/induction.rs` - Rust implementation
- `src/loomlab/induction_ffi.rs` - FFI bridge

---

## 21. 5-Role Hierarchy

The discovery process is organized into five roles with clear responsibilities.

### 21.1 Role Definitions

| Role | Responsibility | Scope |
|------|---------------|-------|
| **Orchestrator** | Resource allocation, timeout management | Session |
| **Controller** | Mode switching, search strategy selection | Problem class |
| **Scientist** | Stagnation detection, intervention | Population |
| **Architect** | Structure detection, decomposition | Instance |
| **Critic** | Solution verification, counterexample generation | Solution |

### 21.2 Information Flow

```
Orchestrator
    ↓ budget, timeout
Controller
    ↓ mode, strategy
Scientist ←→ Ecosystem
    ↓ interventions
Architect
    ↓ decomposition
Critic
    ↑ verification result
```

### 21.3 Laws vs Loops Doctrine

**Loom handles:**
- Declarative specifications (contracts, laws)
- Structure definitions (carriers, relations)
- Pure transformations (functors, natural transformations)

**Rust handles:**
- Hot loops (propagation, enumeration)
- Mutable state (EdgeState, decision trail)
- System integration (FFI, I/O)

**Principle:** "Laws in Loom, Loops in Rust"

### 21.4 Implementation

**Files:**
- `src/loomlab/orchestrator.rs` - Session management
- `src/loomlab/controller/mod.rs` - Mode switching
- `src/loomlab/scientist/mod.rs` - Intervention logic
- `src/loomlab/architect/mod.rs` - Decomposition
- `src/loomlab/critic/mod.rs` - Verification

// docs\specifications\11_void_layer.md
> The Void Layer provides the pure category-theoretic foundation: morphism enumeration via Free Monoidal Categories, path-finding as algorithm discovery.

---

## 1. Executive Summary

The Void Layer is a fundamental architectural pivot from "Type-Directed Program Synthesis" to "Pure Category-Theoretic Morphism Enumeration." Instead of checking whether programs satisfy types, we enumerate paths in a Free Monoidal Category and verify diagram commutativity.

**Core Insight:** An algorithm is not a function with an implementation. An algorithm is a **path** in the category generated by primitive morphisms. Discovery is path-finding. Optimization is path contraction.

---

## 2. Motivation

### 2.1 The Problem with Types

Traditional program synthesis uses types as the search constraint:
```
Goal: Find program P such that P : Input -> Output
```

This has fundamental limitations:
1. **Types are human artifacts** - They encode our classification, not mathematical truth
2. **Type-checking is syntactic** - It doesn't capture semantic equivalence
3. **Types constrain prematurely** - We assume we know the structure before we find it

### 2.2 The Category-Theoretic Alternative

In category theory, objects are defined **solely by their morphisms**. We don't ask "what is X?" We ask "what arrows leave/enter X?"

```
Goal: Find morphism m : A → B in the Free Monoidal Category F(Σ)
```

Where:
- `A`, `B` are opaque objects (just labels)
- `Σ` is a signature (set of generating morphisms)
- `F(Σ)` is the free category generated by `Σ`

### 2.3 Why This Enables Zero-Prior Discovery

With types: We must know the structure to write a type.
With categories: We enumerate ALL paths, then discover which ones work.

The Void Layer enables:
- **Full algorithmic atomicity** - Start with primitives, discover everything
- **No pre-loaded knowledge** - Only mathematical axioms (composition, tensor)
- **Emergent abstraction** - Common sub-paths become new generators

---

## 3. Architecture Overview

### 3.1 The 4-Layer Stack

```
┌─────────────────────────────────────────────────────────────────┐
│  LAYER 3: DOMAIN LABORATORIES                                   │
│  observatory/, monsters/, dreamcoder/                           │
│  (Unchanged - problem-specific tools)                           │
└─────────────────────────────────────────────────────────────────┘
                            ↓ Uses
┌─────────────────────────────────────────────────────────────────┐
│  LAYER 2: STRUCTURE DETECTION                                   │
│  algebraic/ → Lawvere models                                    │
│  categorical/ → Adjunction + Kan extensions                     │
│  blind_explorer/ → Compression (unchanged)                      │
└─────────────────────────────────────────────────────────────────┘
                            ↓ Built on
┌─────────────────────────────────────────────────────────────────┐
│  LAYER 1: SHEAF & TRANSPORT                                     │
│  sheaf/ → Stalks = Objects, Restrictions = Morphisms            │
│  transport/ → Refactored to use Void primitives                 │
└─────────────────────────────────────────────────────────────────┘
                            ↓ Built on
┌─────────────────────────────────────────────────────────────────┐
│  LAYER 0: THE VOID (NEW)                                        │
│  void/category.rs   - Object, Morphism, Operation               │
│  void/lawvere.rs    - LawvereTheory, Equation, Model            │
│  void/enumerator.rs - MonoidalEnumerator, hom_set()             │
│  void/yoneda.rs     - YonedaProbe, execute(), equivalent()      │
│  void/metrics.rs    - Universal metrics (H, LZ, β_k)            │
│  void/kan.rs        - Left/Right Kan extensions                 │
└─────────────────────────────────────────────────────────────────┘
```

### 3.2 Key Principle: Programs ARE Morphisms

| Old Mental Model | New Mental Model |
|-----------------|------------------|
| Program P has type A → B | Morphism m : A → B in category C |
| Run P on input x | Apply functor Eval : C → Set |
| Optimize P | Find shorter path m' ≅ m |
| Parallelize P | Find tensor m' ⊗ m'' ≅ m |
| Debug P | Check diagram commutes |

---

## 4. Module Specifications

### 4.1 void/category.rs - The Categorical Kernel

#### 4.1.1 Object

An Object is an opaque identifier. It has no internal structure - only morphisms define it.

```rust
/// An Object in the category - defined only by its identity
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Object(pub Uuid);

impl Object {
    pub fn new() -> Self { Object(Uuid::new_v4()) }

    /// Named object for readability (ID still matters)
    pub fn named(name: &str) -> Self {
        // Deterministic UUID from name for reproducibility
        Object(Uuid::new_v5(&Uuid::NAMESPACE_OID, name.as_bytes()))
    }
}
```

#### 4.1.2 Morphism

A Morphism is an arrow between objects. In a Monoidal Category, domains and codomains are lists (tensor products).

```rust
/// A Morphism f : A₁ ⊗ A₂ ⊗ ... → B₁ ⊗ B₂ ⊗ ...
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct Morphism {
    /// Unique identifier
    pub id: Uuid,
    /// Domain (source objects as tensor product)
    pub dom: Vec<Object>,
    /// Codomain (target objects as tensor product)
    pub cod: Vec<Object>,
    /// The operation this morphism represents
    pub op: Operation,
}
```

#### 4.1.3 Operation

Operations are the building blocks of morphisms.

```rust
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum Operation {
    /// Atomic generator from a Lawvere theory
    Generator(GeneratorId),

    /// Identity morphism: id_A : A → A
    Identity(Object),

    /// Composition: g ∘ f (first f, then g)
    /// Requires: f.cod == g.dom
    Compose(Box<Morphism>, Box<Morphism>),

    /// Tensor product: f ⊗ g (f and g in parallel)
    /// dom = f.dom ++ g.dom, cod = f.cod ++ g.cod
    Tensor(Box<Morphism>, Box<Morphism>),

    /// Symmetry (braiding): σ_{A,B} : A ⊗ B → B ⊗ A
    Symmetry(Object, Object),

    /// Associator: α : (A ⊗ B) ⊗ C → A ⊗ (B ⊗ C)
    Associator(Object, Object, Object),

    /// Left unitor: λ : I ⊗ A → A
    LeftUnitor(Object),

    /// Right unitor: ρ : A ⊗ I → A
    RightUnitor(Object),
}

/// Reference to a generator in a Lawvere theory
#[derive(Clone, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub struct GeneratorId {
    pub theory: String,
    pub name: String,
}
```

#### 4.1.4 Core Operations

```rust
impl Morphism {
    /// Create identity morphism
    pub fn identity(obj: Object) -> Self;

    /// Compose two morphisms (g after f)
    pub fn compose(f: Self, g: Self) -> Result<Self, ComposeError>;

    /// Tensor product (parallel composition)
    pub fn tensor(f: Self, g: Self) -> Self;

    /// Check if two morphisms have compatible types for composition
    pub fn composable(&self, other: &Self) -> bool;

    /// Description length (for MDL-based selection)
    pub fn description_length(&self) -> usize;

    /// Flatten nested compositions for canonical form
    pub fn flatten(&self) -> Self;
}
```

### 4.2 void/lawvere.rs - Algebraic Theories

A Lawvere Theory defines a "kind" of algebraic structure through generators and equations.

#### 4.2.1 LawvereTheory

```rust
/// A Lawvere Theory: generators + equations
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LawvereTheory {
    /// Name of the theory
    pub name: String,

    /// The generic object (carrier)
    pub objects: Vec<Object>,

    /// Generating morphisms (the "operations")
    pub generators: Vec<Generator>,

    /// Equations that must hold (diagram commutativity)
    pub equations: Vec<Equation>,
}

/// A generator in a Lawvere theory
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Generator {
    pub id: GeneratorId,
    pub dom: Vec<Object>,
    pub cod: Vec<Object>,
    pub description: String,
}

/// An equation: two morphisms that must be equal
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Equation {
    pub name: String,
    pub lhs: Morphism,
    pub rhs: Morphism,
}
```

#### 4.2.2 Standard Theories

```rust
impl LawvereTheory {
    /// Theory of Monoids: (M, ·, e) with associativity and identity
    pub fn monoid() -> Self;

    /// Theory of Groups: Monoid + inverse
    pub fn group() -> Self;

    /// Theory of Semirings: (S, +, ·, 0, 1)
    pub fn semiring() -> Self;

    /// Theory of Categories: Objects + Morphisms + Composition
    pub fn small_category() -> Self;

    /// Empty theory (for zero-prior discovery)
    pub fn empty() -> Self;

    /// Add a generator to the theory
    pub fn with_generator(self, gen: Generator) -> Self;

    /// Add an equation to the theory
    pub fn with_equation(self, eq: Equation) -> Self;
}
```

#### 4.2.3 Models

A Model interprets a Lawvere theory in a concrete category (usually Set).

```rust
/// A model of a Lawvere theory
pub trait Model {
    type Value: Clone;

    /// Interpret an object as a set
    fn interpret_object(&self, obj: &Object) -> HashSet<Self::Value>;

    /// Interpret a generator as a function
    fn interpret_generator(&self, gen: &GeneratorId, inputs: Vec<Self::Value>) -> Self::Value;

    /// Check if an equation holds in this model
    fn check_equation(&self, eq: &Equation) -> bool;
}
```

### 4.3 void/enumerator.rs - The Synthesis Engine

The Monoidal Enumerator finds all morphisms between two objects up to a given depth.

#### 4.3.1 MonoidalEnumerator

```rust
/// Enumerates morphisms in the free monoidal category
pub struct MonoidalEnumerator {
    /// The underlying Lawvere theory
    pub theory: LawvereTheory,

    /// Cache of computed hom-sets
    cache: HashMap<(Vec<Object>, Vec<Object>, usize), Vec<Morphism>>,

    /// Observational equivalence classes (for pruning)
    equiv_classes: HashMap<MorphismSignature, Vec<Morphism>>,

    /// Configuration
    pub config: EnumeratorConfig,
}

#[derive(Clone, Debug)]
pub struct EnumeratorConfig {
    /// Maximum enumeration depth
    pub max_depth: usize,

    /// Maximum number of morphisms to enumerate
    pub max_morphisms: usize,

    /// Enable observational equivalence pruning
    pub use_obs_equiv: bool,

    /// Maximum intermediate object width (for tensor splits)
    pub max_width: usize,
}
```

#### 4.3.2 Core Enumeration

```rust
impl MonoidalEnumerator {
    /// Find all morphisms from source to target up to depth k
    pub fn hom_set(
        &mut self,
        source: Vec<Object>,
        target: Vec<Object>,
        depth: usize
    ) -> Vec<Morphism> {
        // Memoization check
        if let Some(cached) = self.cache.get(&(source.clone(), target.clone(), depth)) {
            return cached.clone();
        }

        let mut results = Vec::new();

        // Base case: depth 0
        if depth == 0 {
            return results;
        }

        // 1. Direct generators
        results.extend(self.find_generators(&source, &target));

        // 2. Identity (if source == target)
        if source == target && source.len() == 1 {
            results.push(Morphism::identity(source[0].clone()));
        }

        // 3. Composition: find intermediate objects
        for mid in self.candidate_intermediates(&source, &target) {
            let firsts = self.hom_set(source.clone(), mid.clone(), depth - 1);
            let seconds = self.hom_set(mid, target.clone(), depth - 1);

            for f in &firsts {
                for g in &seconds {
                    if let Ok(composed) = Morphism::compose(f.clone(), g.clone()) {
                        results.push(composed);
                    }
                }
            }
        }

        // 4. Tensor products (parallel composition)
        results.extend(self.enumerate_tensors(&source, &target, depth));

        // 5. Structural morphisms (symmetry, associator)
        results.extend(self.structural_morphisms(&source, &target));

        // Prune by observational equivalence
        if self.config.use_obs_equiv {
            results = self.prune_equivalent(results);
        }

        // Cache and return
        self.cache.insert((source, target, depth), results.clone());
        results
    }

    /// Enumerate tensor product decompositions
    fn enumerate_tensors(
        &mut self,
        source: &[Object],
        target: &[Object],
        depth: usize
    ) -> Vec<Morphism>;

    /// Generate candidate intermediate objects
    fn candidate_intermediates(
        &self,
        source: &[Object],
        target: &[Object]
    ) -> Vec<Vec<Object>>;

    /// Prune observationally equivalent morphisms
    fn prune_equivalent(&self, morphisms: Vec<Morphism>) -> Vec<Morphism>;
}
```

### 4.4 void/yoneda.rs - Observational Equivalence

The Yoneda Probe tests morphisms for equivalence by execution.

#### 4.4.1 YonedaProbe

```rust
/// Tests morphisms for observational equivalence
pub struct YonedaProbe<M: Model> {
    /// The concrete model to execute in
    pub model: M,

    /// Test inputs for each object
    pub test_inputs: HashMap<Object, Vec<M::Value>>,

    /// Configuration
    pub config: ProbeConfig,
}

#[derive(Clone, Debug)]
pub struct ProbeConfig {
    /// Number of random inputs to test
    pub num_tests: usize,

    /// Tolerance for floating-point comparison
    pub epsilon: f64,
}
```

#### 4.4.2 Execution and Equivalence

```rust
impl<M: Model> YonedaProbe<M> {
    /// Execute a morphism on an input
    pub fn execute(&self, morphism: &Morphism, input: Vec<M::Value>) -> Vec<M::Value> {
        match &morphism.op {
            Operation::Generator(gen) => {
                vec![self.model.interpret_generator(gen, input)]
            }
            Operation::Identity(_) => input,
            Operation::Compose(f, g) => {
                let mid = self.execute(f, input);
                self.execute(g, mid)
            }
            Operation::Tensor(f, g) => {
                let (left_in, right_in) = self.split_input(&input, f, g);
                let left_out = self.execute(f, left_in);
                let right_out = self.execute(g, right_in);
                [left_out, right_out].concat()
            }
            Operation::Symmetry(_, _) => {
                // Swap the two components
                vec![input[1].clone(), input[0].clone()]
            }
            // ... other structural morphisms
        }
    }

    /// Test if two morphisms are observationally equivalent
    pub fn equivalent(&self, f: &Morphism, g: &Morphism) -> bool {
        if f.dom != g.dom || f.cod != g.cod {
            return false;
        }

        for _ in 0..self.config.num_tests {
            let input = self.random_input(&f.dom);
            let f_out = self.execute(f, input.clone());
            let g_out = self.execute(g, input);

            if !self.values_equal(&f_out, &g_out) {
                return false;
            }
        }
        true
    }

    /// Check if an equation holds
    pub fn check_equation(&self, eq: &Equation) -> bool {
        self.equivalent(&eq.lhs, &eq.rhs)
    }
}
```

### 4.5 void/metrics.rs - Universal Observation

Universal metrics that apply to any discrete structure.

#### 4.5.1 UniversalMetric Trait

```rust
/// A metric that can be computed on any structure
pub trait UniversalMetric {
    type Input;
    type Output;

    fn compute(&self, input: &Self::Input) -> Self::Output;
    fn name(&self) -> &'static str;
}
```

#### 4.5.2 Implemented Metrics

```rust
/// Shannon entropy of a sequence
pub struct ShannonEntropy;

/// Lempel-Ziv complexity (approximates Kolmogorov)
pub struct LempelZivComplexity;

/// Betti numbers (topological holes)
pub struct BettiNumbers {
    pub max_dimension: usize,
}

/// Automorphism group size (symmetry)
pub struct AutomorphismCount;

/// Execution trace entropy
pub struct TraceEntropy;
```

### 4.6 void/kan.rs - Generalization via Kan Extensions

#### 4.6.1 Left Kan Extension

```rust
/// Left Kan extension: best approximation from examples
pub struct LeftKanExtension<F: Functor> {
    /// The functor to extend
    pub functor: F,

    /// The small category of examples
    pub examples: SmallCategory,

    /// The target category
    pub target: Category,
}

impl<F: Functor> LeftKanExtension<F> {
    /// Compute the extension at an object
    pub fn extend(&self, obj: &Object) -> F::Target {
        // Colimit over the comma category (obj ↓ inclusion)
        self.colimit_over_comma(obj)
    }

    /// The unit of the Kan extension
    pub fn unit(&self) -> NaturalTransformation;
}
```

---

## 5. Integration Plan

### 5.1 Phase 1: Core Void Layer (Priority: Critical)

| File | Description | Complexity | Dependencies |
|------|-------------|------------|--------------|
| `void/category.rs` | Object, Morphism, Operation | Medium | None |
| `void/lawvere.rs` | LawvereTheory, Equation | Medium | category.rs |
| `void/mod.rs` | Module organization | Low | All void/ |

### 5.2 Phase 2: Enumeration Engine (Priority: Critical)

| File | Description | Complexity | Dependencies |
|------|-------------|------------|--------------|
| `void/enumerator.rs` | MonoidalEnumerator | High | category.rs, lawvere.rs |

### 5.3 Phase 3: Execution & Equivalence (Priority: High)

| File | Description | Complexity | Dependencies |
|------|-------------|------------|--------------|
| `void/yoneda.rs` | YonedaProbe, execute() | Medium | category.rs |
| `void/metrics.rs` | Universal metrics | Medium | None |

### 5.4 Phase 4: Generalization (Priority: Medium)

| File | Description | Complexity | Dependencies |
|------|-------------|------------|--------------|
| `void/kan.rs` | Kan extensions | High | All previous |

### 5.5 Phase 5: Integration (Priority: Medium)

| Task | Description |
|------|-------------|
| Refactor `transport.rs` | Use Void types instead of strings |
| Adapt `sheaf/stalk.rs` | Stalks → Objects, Restrictions → Morphisms |
| Adapt `algebraic.rs` | Structures → Lawvere models |

---

## 6. Example: Discovering Nearest-Neighbor

### 6.1 Setup

```rust
// Define the theory of TSP primitives
let theory = LawvereTheory::empty()
    .with_object(Object::named("City"))
    .with_object(Object::named("Distance"))
    .with_object(Object::named("Tour"))
    .with_generator(Generator {
        id: GeneratorId::new("tsp", "distance"),
        dom: vec![city.clone(), city.clone()],
        cod: vec![distance.clone()],
        description: "Get distance between two cities",
    })
    .with_generator(Generator {
        id: GeneratorId::new("tsp", "min"),
        dom: vec![distance.clone(), distance.clone()],
        cod: vec![distance.clone()],
        description: "Minimum of two distances",
    })
    .with_generator(Generator {
        id: GeneratorId::new("tsp", "nearest"),
        dom: vec![city.clone()],
        cod: vec![city.clone()],
        description: "Find nearest unvisited city",
    })
    .with_generator(Generator {
        id: GeneratorId::new("tsp", "visit"),
        dom: vec![tour.clone(), city.clone()],
        cod: vec![tour.clone()],
        description: "Add city to tour",
    });
```

### 6.2 Enumeration

```rust
let mut enumerator = MonoidalEnumerator::new(theory);

// Find all morphisms from [City] to [Tour] up to depth 5
let algorithms = enumerator.hom_set(
    vec![city.clone()],
    vec![tour.clone()],
    5
);

// This will discover:
// 1. visit(empty, start)  -- trivial
// 2. visit(visit(empty, start), nearest(start))  -- NN step 1
// 3. Compositions thereof -- full NN algorithm
```

### 6.3 Selection

```rust
// Execute each on test instances
let probe = YonedaProbe::new(TSPModel::new());
let mut results: Vec<(Morphism, f64)> = vec![];

for alg in algorithms {
    let quality = evaluate_tour_quality(&probe, &alg, &test_instances);
    let complexity = alg.description_length();

    // MDL: prefer short programs that work
    let score = quality / (complexity as f64);
    results.push((alg, score));
}

results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
let best = &results[0].0;
```

---

## 7. Safety Properties

### 7.1 Termination

- Enumeration is bounded by `max_depth` and `max_morphisms`
- No infinite loops possible in finite categories

### 7.2 Soundness

- All generated morphisms are well-typed (dom/cod match)
- Composition only succeeds if types align
- Equations verified by execution

### 7.3 Resource Bounds

- Memory bounded by cache size limits
- Time bounded by enumeration depth
- Parallel enumeration has work-stealing limits

---

## 8. Success Criteria

1. **Enumeration completeness**: For depth k, enumerate ALL valid paths
2. **Observational soundness**: Equivalent morphisms produce equal outputs
3. **Discovery capability**: Rediscover known algorithms (NN, 2-opt) from primitives
4. **Performance**: Enumerate depth-5 paths in < 1 second for small theories
5. **Integration**: Sheaf and transport modules use Void types

---

## 9. Galois-Braid Formalism

The Galois-Braid formalism provides a categorical framework for understanding search strategies and their histories.

### 9.1 Strategy as Galois Morphism

A **strategy** is a Galois connection between abstract and concrete search spaces:

```
α: Concrete → Abstract  (abstraction)
γ: Abstract → Concrete  (concretization)

γ ∘ α ⊇ id  (soundness: abstraction loses information)
α ∘ γ ⊆ id  (optimality: concretization is precise)
```

**Application to TSP:**
```rust
pub struct GaloisStrategy {
    /// Abstract: Partition of edges by estimated quality
    abstract_space: PartitionLattice,
    /// Concrete: Actual edge selections
    concrete_space: EdgeState,
}

impl GaloisStrategy {
    /// Lift concrete decision to abstract level
    pub fn abstract_decision(&self, edge: Edge, selected: bool)
        -> AbstractDecision {
        let partition_class = self.abstract_space.find_class(&edge);
        AbstractDecision { class: partition_class, selected }
    }

    /// Lower abstract strategy to concrete actions
    pub fn concretize(&self, abstract_strategy: &AbstractStrategy)
        -> Vec<(Edge, bool)> {
        abstract_strategy.decisions.iter()
            .flat_map(|d| self.abstract_space.members(&d.class)
                .map(|e| (e, d.selected)))
            .collect()
    }
}
```

### 9.2 History as Braid

Search traces form a **braid group** under equivalence:

```
Braid group B_n:
- Generators: σ_1, ..., σ_{n-1} (crossings)
- Relations:
  - σ_i σ_j = σ_j σ_i  if |i-j| > 1  (far commutativity)
  - σ_i σ_{i+1} σ_i = σ_{i+1} σ_i σ_{i+1}  (Yang-Baxter / Reidemeister III)
```

**Application:** Two search traces are equivalent if they differ only by:
1. Reordering independent decisions (far commutativity)
2. Applying Reidemeister moves (local reorganization)

```rust
pub struct BraidHistory {
    generators: Vec<BraidGenerator>,
}

#[derive(Clone)]
pub enum BraidGenerator {
    Sigma(usize),      // σ_i: swap strands i and i+1
    SigmaInv(usize),   // σ_i^{-1}: inverse swap
}

impl BraidHistory {
    /// Reduce braid word via relations
    pub fn reduce(&self) -> BraidHistory {
        let mut word = self.generators.clone();
        loop {
            let before = word.len();
            word = self.apply_relations(word);
            if word.len() == before { break; }
        }
        BraidHistory { generators: word }
    }

    /// Check if two histories are equivalent
    pub fn equivalent(&self, other: &BraidHistory) -> bool {
        self.reduce().generators == other.reduce().generators
    }
}
```

### 9.3 Galois-Braid Invariants

The **Galois-Braid invariant** of a search trace:

```rust
pub struct GaloisBraidInvariant {
    /// Permutation induced by braid (forgetful to S_n)
    pub permutation: Permutation,
    /// Writhe (algebraic crossing number)
    pub writhe: i32,
    /// Partition refinement sequence
    pub abstraction_trace: Vec<PartitionId>,
}

impl GaloisBraidInvariant {
    pub fn from_history(history: &BraidHistory, strategy: &GaloisStrategy)
        -> Self {
        let permutation = history.to_permutation();
        let writhe = history.writhe();
        let abstraction_trace = history.map_to_abstractions(strategy);
        Self { permutation, writhe, abstraction_trace }
    }
}
```

**Utility:** Invariants enable:
- **Deduplication:** Skip equivalent search traces
- **Transfer:** Apply learned strategies across similar problems
- **Analysis:** Understand which decisions matter

### 9.4 Implementation Files

| File | Purpose |
|------|---------|
| ~~`src/loomlab/void/galois.rs`~~ | *Planned: Galois connection framework* |
| ~~`src/loomlab/void/braid.rs`~~ | *Planned: Braid group operations* |
| ~~`src/loomlab/void/galois_braid.rs`~~ | *Planned: Combined formalism* |

---

## 10. Algebraic Invariants

The Void Layer computes algebraic invariants that characterize problem structure.

### 10.1 Betti Numbers

Betti numbers β_k count k-dimensional "holes" in a simplicial complex:

```rust
impl SimplicialComplex {
    /// Compute Betti numbers via Smith normal form
    pub fn betti_numbers(&self, max_dim: usize) -> Vec<usize> {
        let mut betti = Vec::new();
        for k in 0..=max_dim {
            let boundary_k = self.boundary_matrix(k);
            let boundary_k1 = self.boundary_matrix(k + 1);

            let kernel_rank = boundary_k.kernel_rank();
            let image_rank = boundary_k1.image_rank();

            betti.push(kernel_rank - image_rank);
        }
        betti
    }
}
```

**Interpretation:**
- β_0: Connected components
- β_1: 1-dimensional holes (loops)
- β_2: 2-dimensional holes (voids)

### 10.2 Euler Characteristic

```rust
impl SimplicialComplex {
    /// χ = β_0 - β_1 + β_2 - β_3 + ...
    pub fn euler_characteristic(&self) -> i32 {
        let betti = self.betti_numbers(self.dimension());
        betti.iter().enumerate()
            .map(|(k, &b)| if k % 2 == 0 { b as i32 } else { -(b as i32) })
            .sum()
    }

    /// Fast computation: χ = Σ (-1)^k * |K_k|
    pub fn euler_characteristic_fast(&self) -> i32 {
        (0..=self.dimension())
            .map(|k| {
                let count = self.simplices_of_dimension(k).len() as i32;
                if k % 2 == 0 { count } else { -count }
            })
            .sum()
    }
}
```

### 10.3 Persistent Homology

Track homology across a filtration:

```rust
pub struct PersistenceDiagram {
    pub points: Vec<PersistencePoint>,
}

pub struct PersistencePoint {
    pub dimension: usize,
    pub birth: f64,
    pub death: f64,  // f64::INFINITY if never dies
}

impl PersistenceDiagram {
    /// Bottleneck distance between diagrams
    pub fn bottleneck_distance(&self, other: &Self) -> f64 {
        // Optimal matching between points
        self.optimal_matching(other).max_distance()
    }

    /// Total persistence (stability measure)
    pub fn total_persistence(&self, p: f64) -> f64 {
        self.points.iter()
            .filter(|pt| pt.death.is_finite())
            .map(|pt| (pt.death - pt.birth).powf(p))
            .sum::<f64>()
            .powf(1.0 / p)
    }
}
```

### 10.4 Implementation Files

| File | Purpose |
|------|---------|
| ~~`src/loomlab/void/betti.rs`~~ | *Planned: Betti number computation* |
| ~~`src/loomlab/void/persistence.rs`~~ | *Planned: Persistent homology* |
| ~~`src/loomlab/void/euler.rs`~~ | *Planned: Euler characteristic* |

---

## 11. References

- [Lawvere, F.W. "Functorial Semantics of Algebraic Theories" (1963)](https://ncatlab.org/nlab/show/Lawvere+theory)
- [Joyal & Street, "The Geometry of Tensor Calculus" (1991)](https://ncatlab.org/nlab/show/string+diagram)
- [DreamCoder: Wake-Sleep Library Learning](https://arxiv.org/abs/2006.08381)
- [Type-Directed Program Synthesis](https://arxiv.org/abs/1510.08121)
- [Program Synthesis by Type-Guided Abstraction Refinement](https://arxiv.org/abs/1911.04091)
- [Artin, E. "Theory of Braids" (1947)](https://www.jstor.org/stable/1969218)
- [Cousot & Cousot, "Abstract Interpretation" (1977)](https://dl.acm.org/doi/10.1145/512950.512973)
- [Edelsbrunner & Harer, "Computational Topology" (2010)](https://www.ams.org/books/mbk/069/)

// docs\specifications\12_compositional_hypothesis_engine.md
**Dependencies:** Void Layer (Spec 11)

> The Compositional Hypothesis Engine uses Entity-Component-System architecture for hypothesis management: Entities = Morphisms, Components = Ledgers, Systems = Pure Functions.

---

## 1. Executive Summary

The Compositional Hypothesis Engine replaces inheritance-based "Organism" design with a pure **Entity-Component-System (ECS)** architecture where:

- **Entities** = Pure Morphisms (logic only)
- **Components** = Independent Ledgers (bookkeeping)
- **Systems** = Pure Functions (dynamics)

This enables:
- No inheritance hierarchies
- Independent extension of any dimension
- Pure composition throughout
- Direct alignment with the Void Layer's categorical foundations

---

## 2. The Three Planes

### 2.1 Logic Plane: Morphism Pool

The pool contains pure morphisms from the Void Layer. Each morphism has type:

```
ModeSignals → ControllerAction
```

Morphisms know nothing about energy, evidence, or lineage. They are pure logic.

```rust
pub struct MorphismPool {
    morphisms: Vec<Morphism>,
}
```

### 2.2 State Plane: Independent Ledgers

Ledgers are `HashMap<MorphismId, Metadata>` structures that track aspects of morphisms:

| Ledger | Maps To | Purpose |
|--------|---------|---------|
| `EnergyLedger` | `f64` | Thermodynamic balance |
| `EvidenceLedger` | `EvidenceTier` | Verification status |
| `LineageLedger` | `Vec<Uuid>` | Ancestry tracking |

Ledgers are independent. Adding a new dimension (e.g., `HardwareLedger`) requires no changes to existing code.

### 2.3 Dynamics Plane: Pure Function Systems

Systems are functions `(Pool, Ledgers, Context) → (Pool, Ledgers)`:

| System | Input | Output | Purpose |
|--------|-------|--------|---------|
| `metabolism` | EnergyLedger | EnergyLedger | Deduct complexity cost |
| `selection` | Pool + Ledgers | Selected ID | Pick best hypothesis |
| `extinction` | Pool + EnergyLedger | Pool | Remove bankrupt |
| `mutation` | Pool + LineageLedger | Pool | Create children |
| `promotion` | EvidenceLedger | EvidenceLedger | Upgrade tiers |

---

## 3. Key Design Decisions

### 3.1 No Probability

All operations are deterministic:
- **Selection:** Rank by Solomonoff score, take max (not sample)
- **Mutation:** Hash-indexed traversal (not PRNG)
- **Extinction:** Threshold-based (not probabilistic survival)

### 3.2 MDL Throughout

The Minimum Description Length principle drives everything:
- **Energy cost:** Proportional to `description_length()`
- **Selection:** Maximize `energy / description_length`
- **Mutation bias:** Prefer simplifying mutations

### 3.3 Void Layer Integration

- Morphisms are `Morphism` from `void/category.rs`
- `description_length()` uses Void serialization
- Mutation vocabulary is Void generators

---

## 4. Module Structure

```
src/loomlab/hypothesis/
├── mod.rs           # Re-exports
├── pool.rs          # MorphismPool
├── ledgers.rs       # EnergyLedger, EvidenceLedger, LineageLedger
├── traversal.rs     # MDLBiasedTraversal (hash-indexed mutation)
├── systems.rs       # Pure function systems
└── ecosystem.rs     # Orchestrator
```

---

## 5. Detailed Specifications

### 5.1 pool.rs

```rust
/// Type witnesses for the switching category
pub fn signals_type() -> Vec<Object>;
pub fn action_type() -> Vec<Object>;

/// Pure container of morphisms
pub struct MorphismPool {
    morphisms: Vec<Morphism>,
}

impl MorphismPool {
    pub fn new() -> Self;
    pub fn add(&mut self, m: Morphism) -> Result<(), TypeError>;
    pub fn remove(&mut self, id: Uuid);
    pub fn retain(&mut self, f: impl Fn(&Morphism) -> bool);
    pub fn iter(&self) -> impl Iterator<Item = &Morphism>;
    pub fn get(&self, id: Uuid) -> Option<&Morphism>;
    pub fn ids(&self) -> impl Iterator<Item = Uuid>;
    pub fn len(&self) -> usize;
}
```

### 5.2 ledgers.rs

```rust
/// Energy bookkeeping
pub struct EnergyLedger {
    balances: HashMap<Uuid, f64>,
    rates: HashMap<Uuid, f64>,
}

impl EnergyLedger {
    pub fn register(&mut self, id: Uuid, balance: f64, rate: f64);
    pub fn balance(&self, id: &Uuid) -> f64;
    pub fn debit(&mut self, id: &Uuid, amount: f64);
    pub fn credit(&mut self, id: &Uuid, amount: f64);
    pub fn is_bankrupt(&self, id: &Uuid) -> bool;
    pub fn remove(&mut self, id: &Uuid);
}

/// Evidence tiers (deterministic thresholds)
#[derive(PartialOrd, Ord)]
pub enum EvidenceTier {
    Untested,
    Correlated,
    Robust,
    Proven,
}

/// Evidence bookkeeping
pub struct EvidenceLedger {
    tiers: HashMap<Uuid, EvidenceTier>,
    successes: HashMap<Uuid, usize>,
    failures: HashMap<Uuid, usize>,
}

/// Lineage bookkeeping
pub struct LineageLedger {
    parents: HashMap<Uuid, Vec<Uuid>>,
    generation: HashMap<Uuid, u64>,
}

/// Bundle of all ledgers
pub struct Ledgers {
    pub energy: EnergyLedger,
    pub evidence: EvidenceLedger,
    pub lineage: LineageLedger,
}
```

### 5.3 traversal.rs

```rust
/// Hash-indexed mutation traversal (deterministic, good coverage)
pub struct MDLBiasedTraversal {
    vocabulary: Vec<GeneratorId>,
}

impl MDLBiasedTraversal {
    pub fn new(vocabulary: Vec<GeneratorId>) -> Self;

    /// Get the nth mutation of a morphism (deterministic)
    pub fn nth_mutation(&self, parent: &Morphism, n: u64) -> Morphism;

    /// Generate children with MDL bias
    pub fn children(
        &self,
        parent: &Morphism,
        generation: u64,
        count: usize,
        max_growth: usize,
    ) -> Vec<Morphism>;
}
```

### 5.4 systems.rs

```rust
/// Context for system execution
pub struct SystemContext {
    pub generation: u64,
    pub signals: ModeSignals,
}

// All systems are pure functions:

pub fn metabolism_system(pool: &MorphismPool, ledgers: &mut Ledgers, ctx: &SystemContext);
pub fn extinction_system(pool: &mut MorphismPool, ledgers: &mut Ledgers, ctx: &SystemContext);
pub fn promotion_system(ledgers: &mut Ledgers, ctx: &SystemContext);
pub fn selection_system(pool: &MorphismPool, ledgers: &Ledgers, ctx: &SystemContext) -> Option<Uuid>;
pub fn mutation_system(
    pool: &mut MorphismPool,
    ledgers: &mut Ledgers,
    ctx: &SystemContext,
    traversal: &MDLBiasedTraversal,
);
```

### 5.5 ecosystem.rs

```rust
/// The orchestrator - composes systems into a tick loop
pub struct Ecosystem {
    pool: MorphismPool,
    ledgers: Ledgers,
    traversal: MDLBiasedTraversal,
    generation: u64,
}

impl Ecosystem {
    pub fn new(vocabulary: Vec<GeneratorId>) -> Self;
    pub fn seed(&mut self, morphisms: impl IntoIterator<Item = Morphism>);
    pub fn tick(&mut self, signals: &ModeSignals) -> Option<Uuid>;
    pub fn record_outcome(&mut self, id: Uuid, impact: f64);
    pub fn stats(&self) -> EcosystemStats;
}
```

---

## 6. The Solomonoff Score

The fitness function is pure MDL:

```rust
fn solomonoff_score(m: &Morphism, ledgers: &Ledgers) -> f64 {
    let energy = ledgers.energy.balance(&m.id);
    let bits = m.description_length() as f64;
    energy / bits.max(1.0)
}
```

Higher score = more energy per bit of description = better compression.

---

## 7. Mutation Traversal (Deterministic)

Instead of PRNG, use hash-indexed selection:

```rust
fn nth_mutation(&self, parent: &Morphism, n: u64) -> Morphism {
    // Hash determines mutation type and parameters
    let hash = blake3::hash(&[parent.id.as_bytes(), &n.to_le_bytes()].concat());
    let bytes = hash.as_bytes();

    let mutation_type = bytes[0] % 4;
    let position = bytes[1] as usize % parent.op_count().max(1);
    let new_op = &self.vocabulary[bytes[2] as usize % self.vocabulary.len()];

    match mutation_type {
        0 => parent.with_insertion(position, new_op),
        1 => parent.with_deletion(position),
        2 => parent.with_swap(position, (position + bytes[3] as usize) % parent.op_count()),
        3 => parent.with_replacement(position, new_op),
        _ => unreachable!(),
    }
}
```

This is deterministic (reproducible from parent + index) but has good coverage.

---

## 8. Integration with Controller

The Ecosystem replaces the "hypothesis pool" in the Controller:

```rust
impl UnifiedController {
    pub fn step(&mut self, signals: &ModeSignals) -> ControllerAction {
        // Let ecosystem select best hypothesis
        if let Some(selected_id) = self.ecosystem.tick(signals) {
            let morphism = self.ecosystem.pool.get(selected_id).unwrap();

            // Execute the morphism to get action
            let action = self.execute_hypothesis(morphism, signals);

            return action;
        }

        ControllerAction::Continue
    }
}
```

---

## 9. Success Criteria

1. **No inheritance:** All composition via function application
2. **Deterministic:** Same seed → same evolution
3. **MDL-driven:** Simpler hypotheses favored
4. **Extensible:** New ledgers without code changes
5. **Testable:** Each system testable in isolation
6. **Integrated:** Uses Void Layer morphisms directly

---

## 10. Test Plan

| Test | Description |
|------|-------------|
| `test_pool_add_remove` | Basic pool operations |
| `test_ledger_independence` | Ledgers don't affect each other |
| `test_metabolism_deducts` | Energy decreases by rate |
| `test_extinction_removes_bankrupt` | Zero energy → removed |
| `test_selection_prefers_simple` | Lower description length wins |
| `test_mutation_deterministic` | Same input → same output |
| `test_ecosystem_tick` | Full tick cycle works |
| `test_solomonoff_score` | Score formula correct |

---

## 11. Integration with Universal Engine

The Ecosystem integrates with the Universal Algebraic Engine (Spec 10, Section 17) for domain-agnostic hypothesis evolution.

### 11.1 Domain-Specific Morphism Pools

Each `OptimizationDomain` implementation provides its own morphism vocabulary:

```rust
impl MorphismPool {
    pub fn from_domain<D: OptimizationDomain>(domain: &D) -> Self {
        let mut pool = MorphismPool::new();

        // Add domain-specific generators
        for constraint in domain.constraints() {
            pool.add_generator(constraint.to_morphism());
        }

        // Add propagation morphisms
        pool.add_generator(Morphism::propagate());

        // Add decision morphisms for each element
        for element in domain.elements() {
            pool.add_generator(Morphism::select(element.clone()));
            pool.add_generator(Morphism::remove(element.clone()));
        }

        pool
    }
}
```

### 11.2 Energy from Optimization Quality

Energy ledger balances are updated based on solution quality:

```rust
impl Ecosystem {
    pub fn record_optimization_outcome<D: OptimizationDomain>(
        &mut self,
        morphism_id: Uuid,
        domain: &D,
        solution: &D::Solution,
    ) {
        let quality = domain.evaluate(solution);

        // Better solutions = more energy
        let energy_delta = self.quality_to_energy(quality);
        self.ledgers.energy.credit(&morphism_id, energy_delta);
    }

    fn quality_to_energy(&self, quality: f64) -> f64 {
        // Inverse: lower cost = more energy (for minimization problems)
        1.0 / (1.0 + quality)
    }
}
```

### 11.3 CDCL-Guided Mutation

Conflict analysis informs mutation priorities:

```rust
impl MDLBiasedTraversal {
    pub fn cdcl_guided_children<D: OptimizationDomain>(
        &self,
        parent: &Morphism,
        conflicts: &[ConflictClause<D::Element>],
        count: usize,
    ) -> Vec<Morphism> {
        // Bias mutations toward elements involved in conflicts
        let conflict_elements: HashSet<_> = conflicts.iter()
            .flat_map(|c| c.literals.iter())
            .collect();

        let mut children = Vec::new();
        for n in 0..count {
            // Hash-based selection, biased toward conflict elements
            let mutation = self.conflict_biased_mutation(parent, n, &conflict_elements);
            children.push(mutation);
        }
        children
    }
}
```

---

## 12. Thermodynamic Interpretation

The ECS architecture admits a thermodynamic interpretation where the ecosystem evolves toward equilibrium.

### 12.1 Energy Conservation

Total energy is conserved (modulo external injection):

```rust
impl Ecosystem {
    pub fn total_energy(&self) -> f64 {
        self.pool.ids()
            .map(|id| self.ledgers.energy.balance(&id))
            .sum()
    }

    pub fn verify_conservation(&self, before: f64, injected: f64) -> bool {
        let after = self.total_energy();
        let extracted = self.extracted_energy();  // From extinct morphisms
        (after + extracted - injected - before).abs() < 1e-9
    }
}
```

### 12.2 Entropy Increase

System entropy increases monotonically (second law):

```rust
impl Ecosystem {
    pub fn entropy(&self) -> f64 {
        let total = self.total_energy();
        if total == 0.0 { return 0.0; }

        self.pool.ids()
            .map(|id| {
                let p = self.ledgers.energy.balance(&id) / total;
                if p > 0.0 { -p * p.ln() } else { 0.0 }
            })
            .sum()
    }
}
```

### 12.3 Free Energy Minimization

Selection minimizes free energy F = E - TS:

```rust
impl Ecosystem {
    pub fn free_energy(&self, temperature: f64) -> f64 {
        let energy = self.total_energy();
        let entropy = self.entropy();
        energy - temperature * entropy
    }
}
```

**Interpretation:**
- High temperature: Favor diversity (exploration)
- Low temperature: Favor best solutions (exploitation)

