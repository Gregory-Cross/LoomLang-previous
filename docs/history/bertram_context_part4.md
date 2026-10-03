// docs\bertram_context_part4.md
// docs\ATTENTION_AS_ENDOFUNCTOR.md
## Executive Summary

This document synthesizes recent research on the categorical formalization of attention mechanisms, specifically addressing Bertram's question: **How can "Attention" as a mathematical structure (Endofunctor) work within Loom's framework?**

**Key Finding**: Attention weights can be derived **algebraically** via entropy-regularized optimal transport, satisfying Loom's No-Neural Prohibition. We do not train weights; we **derive** them from first principles.

---

## Bertram's Ruling (Context)

> "Attention as a *mathematical structure* (Endofunctor) is interesting, but training weights is forbidden. We discover algorithms, we do not train them."

This document shows how this is achievable.

---

## The Categorical Framework

### 1. Self-Attention as Parametric Endofunctor

From [Self-Attention as a Parametric Endofunctor (arXiv 2501.02931)](https://arxiv.org/html/2501.02931v1):

**Category**: `Para(Vect)` - the 2-category of parametric morphisms
- **Objects**: Finite-dimensional real vector spaces
- **1-morphisms**: Parametric pairs `(P, f)` where `P` is parameter space, `f: P ⊗ X → Y` is linear
- **2-morphisms**: Reparameterizations

**The Endofunctor F**:
```
F: Para(Vect) → Para(Vect)

F maps:
  X (embedding space) ↦ (ℝ^{d_k})^n ⊗ (ℝ^{d_k})^n ⊗ (ℝ^{d_v})^n

With parameter space: AttP := QP ⊕ KP ⊕ VP
```

**Monad Structure**: Stacking attention layers = forming the **free monad** on F.

### 2. Positional Encodings as Monoid Actions

**Additive Case**: Position embeddings `{p_m}` with `p_0 = 0` and `p_{m+m'} = p_m + p_{m'}` are **monoid actions** on embedding space.

**Sinusoidal Case**: Sin/cos encodings are **initial objects** in the category of faithful position-preserving functors. Any other injective positional scheme factors uniquely through them (universal property!).

---

## Algebraic Derivation of Attention Weights

### The Key Insight: Optimal Transport

From [Scaled-Dot-Product Attention as Entropic Optimal Transport](https://www.arxiv.org/pdf/2508.08369):

Standard attention:
```
Attention(Q,K,V) = softmax(QK^T/√d) · V
```

**Reformulated as optimization**:
```
maximize: H(π)  (entropy of attention distribution)
subject to: marginal constraints from Q and K
```

The softmax operation **is** the solution to this entropy-regularized transport problem!

### No Training Required

This means attention weights are:
1. **Derived algebraically** from the Q, K, V projections
2. **Optimal** in an information-theoretic sense
3. **Not learned** - they follow from structure

The scaling factor `1/√d` corresponds to entropy regularization strength.

### Sinkhorn Connection

The softmax normalization implements **one Sinkhorn iteration** - the standard algorithm for entropy-regularized optimal transport. This connects to:
- Wasserstein geometry
- Information geometry (Fisher Information)
- Categorical transport (our existing module!)

---

## The Topos Perspective

From [The Topos of Transformer Networks (arXiv 2403.18415)](https://arxiv.org/html/2403.18415v2):

**Key distinction**:
- Traditional NNs (ReLU, CNN, RNN): Live in a **pretopos** of piecewise-linear functions
- Transformers: Require the **topos completion** (exponential objects)

**Why this matters**: Transformers are **higher-order reasoners**.

The "Choose-Evaluate" factorization:
1. **Choose**: Attention generates weights as function of input (context-dependent)
2. **Evaluate**: Apply the selected linear function

This is **not trainable parameters** but **computed structure**.

---

## Loom Integration Proposal

### Proposal 1: Categorical Attention Primitive

Define in Loom's category theory framework:
```
structure CategoricalAttention where
  -- The embedding category
  EmbedCat : Category

  -- Q, K, V as parametric morphisms
  query : ParametricMorphism EmbedCat
  key   : ParametricMorphism EmbedCat
  value : ParametricMorphism EmbedCat

  -- The attention endofunctor
  F : Endofunctor (Para EmbedCat)

  -- Attention weights derived via optimal transport
  transport : EntropyRegularizedOT query key
```

### Proposal 2: Algebraic Weight Derivation

Instead of training Q, K, V matrices, **derive them** from problem structure:

For TSP:
```
-- Query: "What edge should I visit next?"
-- Key: "What is the cost/geometry of each edge?"
-- Value: "What is the transition along each edge?"

-- Derived from Finsler metric structure:
Q_derived := finsler_gradient(current_position)
K_derived := finsler_indicatrix(neighbor_positions)
V_derived := finsler_geodesic(transitions)

-- Attention weights follow algebraically
α := softmax(Q_derived · K_derived^T / √d)
```

### Proposal 3: Monoid Action Positional Encoding

Use Loom's existing monoid structures for position:
```
-- Position forms a monoid (ℤ, +, 0)
instance : Monoid Position where
  combine := (+)
  identity := 0

-- Positional encoding is a monoid action on embedding space
positional_encode : MonoidAction Position EmbeddingSpace
positional_encode pos emb := emb + embed_position(pos)
```

---

## Application to TSP

### Geometric Attention for Tour Construction

The Finsler bisection algorithm can be enhanced with categorical attention:

1. **Query**: Current tour state (which cities visited)
2. **Key**: Geometric features of unvisited cities (Finsler distances)
3. **Value**: Transition costs and directions

**Attention weights derived algebraically**:
```
-- No training! Weights follow from Finsler geometry
attention_weight(city_i, city_j) =
  exp(-finsler_distance(i,j) / temperature) / Z

where Z is partition function (softmax normalization)
```

This is exactly Gibbs/Boltzmann weighting - a **maximum entropy** distribution!

---

## Bertram's Refinements (Dec 4, 2025)

### Refinement 1: Heat Kernel Connection

> "Optimal Transport with Entropy Regularization *is* Diffusion."

**Mathematical Insight**: The Gibbs/Boltzmann weighting `P ∝ exp(-E/kT)` is the solution to the **Heat Equation**.

From [Understanding Attention with Heat Diffusion (arXiv 2412.18288)](https://arxiv.org/html/2412.18288v1):

**The Drift-Diffusion Equation**:
```
dH/dt = Δ_{g_θ}H + 2⟨∇p/p, ∇H⟩
```

Where:
- **Diffusion term** `Δ_{g_θ}H`: Features spread uniformly (promoting consistency)
- **Drift term** `2⟨∇p/p, ∇H⟩`: Information flows toward higher-density regions

**Softmax IS Heat Kernel**:
```
S_ij = exp(-f_θ(H_i, H_j)/2ε) / Σ_k exp(-f_θ(H_i, H_k)/2ε)
```

This mirrors `h_ε(x,y) = exp(-||x-y||²/2ε)` - the heat kernel from differential geometry.

**Upgrade for Loom**: Replace `softmax` with `HeatKernel`:
```
-- Instead of:
attention := softmax(Q · K^T / √d)

-- Use:
attention := heat_kernel(graph_laplacian, t)
         := exp(-t · L)

where L = D - A (Graph Laplacian)
```

**Proof**: Softmax(QK^T) converges to Heat Kernel as dimensionality d → ∞.

**Benefit**: Heat Kernel `exp(-tΔ)` is intrinsic to geometry (Finsler manifold). It naturally encodes "reachability" and "clustering."

### Refinement 2: Self-Attention as Internal Hom (Dual Structure)

> "In a Compact Closed Category, Hom(X, X) ≅ X* ⊗ X"

From [nLab: Compact Closed Categories](https://ncatlab.org/nlab/show/compact+closed+category):

**The Key Isomorphism**:
```
[A, B] ≃ B ⊗ A*
```

In `FinDimVect` (compact closed), the internal hom equals tensor with dual.

**Application to Attention**:
- Self-Attention: `Hom(X, X) ≅ X* ⊗ X`
- **Q (Query) ∈ X*** - Dual space (co-vectors, functionals)
- **K (Key) ∈ X** - Vector space
- **Q(K)** is the natural pairing (inner product/evaluation)

**Type-Safe Loom Implementation**:
```
-- Enforce at compile time: Q must be co-vectors, K must be vectors
structure TypedAttention (d : Nat) where
  Query : Covector d      -- X* (dual space)
  Key   : Vector d        -- X  (primal space)
  Value : Vector d_v      -- Output space

  -- Natural pairing prevents dimension mismatch
  similarity : Query × Key → Scalar
  similarity (q, k) := q.eval(k)   -- The categorical evaluation map
```

**Upgrade**: Dimension mismatch errors become **type errors** at compile time.

### Refinement 3: The Attention Monad (Context Monad)

> "The Kleisli Category: Programs that return 'attended' values."

**The Monad Definition**:
```
T(X) = Attention(X)  -- "X weighted by context"

-- Kleisli morphism
f : A → T(B)  means  f produces B *weighted by context*
```

**Loom Implementation** (`stdlib/categories/context.loom`):
```
structure ContextMonad (Ctx : Type) where
  -- The type transformer
  T : Type → Type
  T A := (Ctx → Weight) × A    -- Attention weights + value

  -- Return: inject pure value with uniform attention
  pure : A → T A
  pure a := (λ _ => 1.0, a)

  -- Bind: propagate attention weights
  bind : T A → (A → T B) → T B
  bind (w_a, a) f :=
    let (w_b, b) := f a
    (λ ctx => w_a ctx * w_b ctx, b)   -- Multiply weights

  -- Laws hold: associativity, identity
```

**Benefit**: Write "normal" code that automatically attends to relevant context:
```
-- Automatic attention propagation
solve_tsp : Cities → Context (Tour)
solve_tsp cities := do
  nearest ← attend_to nearest_neighbors cities  -- Weighted
  best_angle ← attend_to angular_partition cities  -- Weighted
  combine nearest best_angle  -- Weights compose via bind
```

### Refinement 4: Reliability on Discrete Graphs

> "Risk: Algebraic derivation is stable *if* the metric is smooth. Discrete graphs are not smooth."

**Mitigation: Graph Laplacian Gradients**

From [Discrete Morse Theory](https://en.wikipedia.org/wiki/Discrete_Morse_theory):

Discrete Morse theory provides **gradient vector fields** on discrete structures. For TSP on a graph:

```
-- Graph Laplacian (discrete analog of ∇²)
L := D - A
where:
  D = degree matrix (diagonal)
  A = adjacency matrix

-- Discrete gradient (co-boundary operator)
∇_discrete(cost) := L · cost_vector

-- Query derived from discrete gradient
Q := ∇_discrete(current_costs)

-- Key from adjacency structure
K := adjacency_weights
```

**Why This Works**:
1. Graph Laplacian is well-defined for ANY finite graph
2. Heat kernel `exp(-tL)` is always computable (matrix exponential)
3. Spectral properties encode graph structure (clustering, connectivity)
4. No smoothness assumption required

**Stability Guarantee**:
- Laplacian eigenvalues are non-negative
- Heat kernel entries decay exponentially with graph distance
- Attention weights are numerically stable

### Connection to Bertram's Proposals

1. **Continuous Relaxation**: Attention over continuous density = soft assignment
2. **Conformal Mapping**: Attention in transformed space (the topos completion!)
3. **Renormalization**: Multi-head attention at different scales (coarse ⊣ fine adjunction)

---

## Implementation Roadmap (Bertram Approved)

### Phase A: Mathematical Foundation ✅ COMPLETE (Dec 5, 2025)

**Implemented in `loom_runtime/src/stdlib/tsp_solver.rs`:**

1. ~~Formalize `Para(Vect)` in Loom's category module~~ (Deferred - pragmatic approach taken)
2. ~~Define `Endofunctor` and `FreeMonad` constructions~~ (Deferred)
3. ✅ **Implemented Graph Laplacian with Gaussian Kernel** (lines 688-728):
   ```rust
   // W_ij = exp(-||x_i - x_j||² / σ²)  -- Gaussian kernel
   // D = diag(sum_j W_ij)              -- Degree matrix
   // L = D - W                         -- Unnormalized Laplacian
   fn compute_graph_laplacian(tsp: &TSPFinsler, sigma: f64) -> (Vec<Vec<f64>>, Vec<f64>)
   ```
4. ✅ **Implemented Fiedler Vector via Power Iteration** (lines 773-811):
   ```rust
   // Spectral shift + deflation to find second eigenvector
   fn compute_fiedler_vector(laplacian: &[Vec<f64>], degree: &[f64], max_iter: usize, tol: f64) -> Vec<f64>
   ```
5. ✅ **Implemented Spectral Bisection** (lines 888-952):
   ```rust
   // Partition by sign of Fiedler vector
   fn partition_by_spectral_impl(tsp: &TSPFinsler, ...) -> *const LoomPair<...>
   ```

**Benchmark Results (TSPLIB):**
| Method | eil51 Gap | berlin52 Gap | Average |
|--------|-----------|--------------|---------|
| Geometric (baseline) | 10.49% | 12.28% | 11.39% |
| **Spectral (Heat Kernel)** | **5.43%** | **9.05%** | **7.24%** |
| **Improvement** | 48% | 26% | **36%** |

**Key Insight Validated**: The Fiedler vector captures graph connectivity structure,
enabling cuts where connections are weakest - not where coordinates split arbitrarily.

### Phase B: Algebraic Attention Module (REVISED)

Given the success of Phase A, we should reconsider the approach:

**Original Plan** (Category-theoretic purity):
1. Create `CategoricalAttention` structure with typed Q/K/V
2. Derive Q, K, V from problem geometry

**Revised Plan** (Pragmatic extension):
1. ✅ Already have: Graph Laplacian encodes adjacency (≈ K)
2. ✅ Already have: Fiedler vector encodes partition preferences (≈ attention weights)
3. **NEW**: Add multi-scale attention via σ parameter sweep
4. **NEW**: Implement normalized Laplacian `L_norm = I - D^{-1/2} W D^{-1/2}` for scale-invariance

### Phase C: Context Monad Integration (DEFERRED)

The Context Monad is elegant but may be over-engineering for TSP.
**Reconsider after** Phase B extensions prove out.

### Phase D: TSP Integration ✅ PARTIAL COMPLETE

1. ✅ **Spectral bisection implemented** as `solve_tsp_spectral()`
2. ✅ **Benchmarked against geometric** - 36% improvement
3. ⏳ **Make spectral the default?** - Tradeoff: quality vs speed (spectral is ~10x slower)
4. ⏳ **Hybrid approach**: Use spectral for initial partition, geometric for recursion?

---

## Revised Next Steps (Post Phase A Success)

### Immediate (High Impact):
1. **Normalize Laplacian** - Add `L_norm = I - D^{-1/2} W D^{-1/2}` for better numerical stability
2. **Sigma tuning** - Current uses 2x median NN distance; explore adaptive σ
3. **Hybrid solver** - Spectral at top level, geometric below threshold

### Medium Term:
4. **Multi-scale attention** - Run at multiple σ values, aggregate Fiedler vectors
5. **ch130 benchmark** - Run spectral on the 130-city instance
6. **Approximation bounds** - Spectral partitioning has known theoretical guarantees

### Long Term (Category Theory):
7. **Para(Vect) formalization** - Once practical gains are locked in
8. **Context Monad** - If compositional attention proves necessary
9. **Type-safe Q/K/V** - Compile-time dimension checking

---

## Key Advantages for Loom

1. **No Training**: Weights derived from structure, not learned
2. **Provable**: Optimal transport has rich theory, bounds are derivable
3. **Categorical**: Fits perfectly into MasterGraph/PSG architecture
4. **Composable**: Free monad structure enables principled stacking

---

## References

### Core Papers
1. [Self-Attention as a Parametric Endofunctor](https://arxiv.org/html/2501.02931v1) - Core categorical framework
2. [The Topos of Transformer Networks](https://arxiv.org/html/2403.18415v2) - Higher-order reasoning
3. [Scaled-Dot-Product Attention as Entropic OT](https://www.arxiv.org/pdf/2508.08369) - Algebraic derivation
4. [Understanding Self-Attention with Optimal Transport](https://arxiv.org/html/2312.14820v1) - Regularity analysis

### Heat Kernel and Diffusion
5. [Understanding Attention with Heat Diffusion](https://arxiv.org/html/2412.18288v1) - Drift-diffusion equation
6. [Entropy-Regularized OT and Sinkhorn](https://jmlr.org/papers/v23/20-277.html) - Computational complexity
7. [Geodesic Sinkhorn and Heat Kernel](https://pmc.ncbi.nlm.nih.gov/articles/PMC10557786/) - Manifold OT

### Category Theory
8. [nLab: Compact Closed Categories](https://ncatlab.org/nlab/show/compact+closed+category) - Dual objects, internal hom
9. [nLab: Internal Hom](https://ncatlab.org/nlab/show/internal+hom) - [A,B] ≃ B ⊗ A*
10. [Category Theory for Machine Learning](https://github.com/bgavran/Category_Theory_Machine_Learning) - Survey

### Discrete Structures
11. [Discrete Morse Theory](https://en.wikipedia.org/wiki/Discrete_Morse_theory) - Gradient vector fields
12. [Graph Laplacian and Spectral Clustering](https://math.stackexchange.com/questions/1544640/theoretical-link-between-the-graph-diffusion-heat-kernel-and-spectral-clustering) - Diffusion connection
13. [Graph Algorithms and Optimization (ETH)](https://jonhue.github.io/graph-algorithms-and-optimization/main.pdf) - Laplacian methods

---

## Conclusion

**Attention as Endofunctor is Loom-compatible.** ✓ BERTRAM APPROVED

The key insight is that attention weights are not arbitrary learned parameters - they are **algebraically derived** solutions to an entropy-regularized optimal transport problem. This satisfies Loom's No-Neural Prohibition while gaining the representational power of attention mechanisms.

### Bertram's Final Synthesis

> "This is rigorous mathematics disguised as AI. It fits Loom perfectly."

The key upgrades from Bertram's review:

1. **Heat Kernel > Softmax**: Replace heuristic activation with intrinsic geometric diffusion
2. **Typed Duality**: Q ∈ X* (co-vectors), K ∈ X (vectors) - compile-time type safety
3. **Context Monad**: Compositional attention propagation via Kleisli structure
4. **Graph Laplacian**: Reliable gradients on discrete TSP graphs (no smoothness required)

### For TSP Specifically

We ~~can enhance~~ **HAVE enhanced** Finsler bisection with categorical attention where:
- ✅ **Graph Laplacian** encodes edge connectivity (Gaussian kernel adjacency)
- ✅ **Fiedler vector** provides partition weights (second eigenvector)
- ✅ **Spectral bisection** cuts where connectivity is weakest
- ✅ **36% improvement** over geometric bisection on TSPLIB benchmarks

**Status**: ~~Phase A APPROVED. Proceed with `Para(Vect)` and `HeatKernel` implementation.~~

**✅ Phase A COMPLETE (Dec 5, 2025)**
- Graph Laplacian: `loom_runtime/src/stdlib/tsp_solver.rs:688-728`
- Fiedler Vector: `tsp_solver.rs:773-811`
- Spectral Bisection: `tsp_solver.rs:888-952`
- Benchmark: `tests/test_tsplib_benchmark.rs:400-467`

**Next**: Phase B (normalized Laplacian, multi-scale σ, hybrid solver)

// docs\SRE_ARCHITECTURE.md
## Executive Summary

The Structural Representation Engine (SRE) is the shared core infrastructure for both MAE and LoomLab. It answers the fundamental question:

> **Given a computation C, what mathematical structures can represent it, and which representation enables the most efficient algorithm?**

SRE operates on two levels:
1. **Equivalent representations**: Isomorphic structures (same information, different form)
2. **Permissible representations**: Structure-preserving embeddings (bounded distortion)

---

## The Structure Zoo

Mathematical structures that computations can embed into:

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                         MATHEMATICAL STRUCTURES                             │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ALGEBRAIC                          TOPOLOGICAL                             │
│  ├── Magma                          ├── Topological space                   │
│  ├── Semigroup                      ├── Metric space                        │
│  ├── Monoid                         ├── Manifold                            │
│  ├── Group                          ├── Fiber bundle                        │
│  ├── Ring                           ├── Simplicial complex                  │
│  ├── Field                          └── CW complex                          │
│  ├── Module                                                                 │
│  ├── Vector space                   METRIC/GEOMETRIC                        │
│  └── Algebra                        ├── Euclidean space                     │
│                                     ├── Hyperbolic space                    │
│  ORDER-THEORETIC                    ├── Spherical geometry                  │
│  ├── Partial order (poset)          ├── Tree metric                         │
│  ├── Lattice                        ├── Ultrametric                         │
│  ├── Complete lattice               └── Finsler geometry                    │
│  ├── Boolean algebra                                                        │
│  └── Heyting algebra                GRAPH-THEORETIC                         │
│                                     ├── Graph                               │
│  CATEGORICAL                        ├── DAG                                 │
│  ├── Category                       ├── Tree                                │
│  ├── Functor                        ├── Planar graph                        │
│  ├── Natural transformation         ├── Minor-closed family                 │
│  ├── Adjunction                     └── Bounded treewidth                   │
│  ├── Limit/Colimit                                                          │
│  └── Kan extension                  MEASURE-THEORETIC                       │
│                                     ├── Measure space                       │
│  RELATIONAL                         ├── Probability space                   │
│  ├── Equivalence relation           ├── Information measure                 │
│  ├── Setoid                         └── Entropy structure                   │
│  ├── Preorder                                                               │
│  └── Tolerance relation             DIFFERENTIAL                            │
│                                     ├── Smooth manifold                     │
│  EVENT/CAUSAL                       ├── Lie group                           │
│  ├── Causal structure               ├── Symplectic manifold                 │
│  ├── Event algebra                  └── Riemannian manifold                 │
│  └── Temporal logic                                                         │
│                                                                             │
│  HIGHER-ORDER COMBINATIONS                                                  │
│  ├── Topological group                                                      │
│  ├── Lie algebra                                                            │
│  ├── Algebraic variety                                                      │
│  ├── Scheme                                                                 │
│  ├── Topos                                                                  │
│  └── ∞-category                                                             │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Core Architecture

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                    STRUCTURAL REPRESENTATION ENGINE                         │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌───────────────────────────────────────────────────────────────────────┐  │
│  │                      STRUCTURE CATALOG                                │  │
│  │                                                                       │  │
│  │  For each structure type S:                                           │  │
│  │    - Definition (axioms)                                              │  │
│  │    - Signature (operations, relations)                                │  │
│  │    - Known algorithms (with complexity)                               │  │
│  │    - Embedding methods (from other structures)                        │  │
│  │    - Invariants (what's preserved)                                    │  │
│  │                                                                       │  │
│  └───────────────────────────────────────────────────────────────────────┘  │
│                                 │                                           │
│                                 ▼                                           │
│  ┌───────────────────────────────────────────────────────────────────────┐  │
│  │                      EMBEDDING ENGINE                                 │  │
│  │                                                                       │  │
│  │  Given: Computation C (as graph/expression/PCG)                       │  │
│  │  For each candidate structure S:                                      │  │
│  │                                                                       │  │
│  │    1. ATTEMPT EMBEDDING: φ: C → S                                     │  │
│  │    2. MEASURE DISTORTION: d(φ) = information lost/added               │  │
│  │    3. CHECK PERMISSIBILITY: d(φ) < threshold?                         │  │
│  │                                                                       │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐                   │  │
│  │  │ Algebraic   │  │  Metric     │  │  Graph      │                   │  │
│  │  │ Embedder    │  │  Embedder   │  │  Embedder   │                   │  │
│  │  └─────────────┘  └─────────────┘  └─────────────┘                   │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐                   │  │
│  │  │ Order       │  │ Categorical │  │  Measure    │                   │  │
│  │  │ Embedder    │  │  Embedder   │  │  Embedder   │                   │  │
│  │  └─────────────┘  └─────────────┘  └─────────────┘                   │  │
│  │                                                                       │  │
│  └───────────────────────────────────────────────────────────────────────┘  │
│                                 │                                           │
│                                 ▼                                           │
│  ┌───────────────────────────────────────────────────────────────────────┐  │
│  │                   DISTORTION ANALYZER                                 │  │
│  │              (Information-Theoretic Foundation)                       │  │
│  │                                                                       │  │
│  │  For embedding φ: C → S, compute:                                     │  │
│  │                                                                       │  │
│  │    - KL divergence: D_KL(C || φ⁻¹(S))                                │  │
│  │    - Mutual information: I(C; S)                                      │  │
│  │    - Metric distortion: max stretch / min stretch                     │  │
│  │    - Structural fidelity: preserved invariants                        │  │
│  │                                                                       │  │
│  │  Unified cost:                                                        │  │
│  │    Cost(φ) = Embedding_distortion + Algorithm_complexity              │  │
│  │                                                                       │  │
│  └───────────────────────────────────────────────────────────────────────┘  │
│                                 │                                           │
│                                 ▼                                           │
│  ┌───────────────────────────────────────────────────────────────────────┐  │
│  │                   REPRESENTATION SELECTOR                             │  │
│  │                                                                       │  │
│  │  Given: Set of permissible embeddings {(S_i, φ_i, d_i)}               │  │
│  │                                                                       │  │
│  │  Select: argmin_i [ Cost(φ_i) + BestAlgorithm(S_i) ]                  │  │
│  │                                                                       │  │
│  │  Output:                                                              │  │
│  │    - Best structure S*                                                │  │
│  │    - Embedding φ*                                                     │  │
│  │    - Algorithm A* (optimal for S*)                                    │  │
│  │    - Approximation factor (from distortion)                           │  │
│  │                                                                       │  │
│  └───────────────────────────────────────────────────────────────────────┘  │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Equivalent vs Permissible Representations

### Equivalent Representations

**Definition**: Structures S₁ and S₂ are equivalent representations of C if there exists an isomorphism i: S₁ ↔ S₂ that preserves all relevant structure.

**Examples**:
- Same group, different generators
- Same graph, different adjacency encoding
- Same lattice, different element ordering

**Use**: No information loss. Can switch freely between representations.

### Permissible Representations

**Definition**: Structure S is a permissible representation of C if there exists an embedding φ: C → S with bounded distortion d(φ) < ε.

**Examples**:
- Arbitrary metric → Euclidean (with distortion bound)
- DAG → Tree (with bounded depth increase)
- General graph → Bounded treewidth (with bounded node splitting)

**Use**: Some information loss/approximation, but enables more efficient algorithms.

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                    REPRESENTATION HIERARCHY                                 │
│                                                                             │
│                         ┌─────────────┐                                     │
│                         │  Original   │                                     │
│                         │ Computation │                                     │
│                         │     C       │                                     │
│                         └──────┬──────┘                                     │
│                                │                                            │
│                 ┌──────────────┼──────────────┐                             │
│                 │              │              │                             │
│                 ▼              ▼              ▼                             │
│         ┌─────────────┐ ┌─────────────┐ ┌─────────────┐                    │
│         │ Equivalent  │ │ Equivalent  │ │ Equivalent  │                    │
│         │    Rep 1    │ │    Rep 2    │ │    Rep 3    │                    │
│         │ (isomorphic)│ │ (isomorphic)│ │ (isomorphic)│                    │
│         └──────┬──────┘ └──────┬──────┘ └──────┬──────┘                    │
│                │              │              │                             │
│         ┌──────┴──────┐       │       ┌──────┴──────┐                      │
│         ▼             ▼       ▼       ▼             ▼                      │
│   ┌──────────┐  ┌──────────┐  ...  ┌──────────┐  ┌──────────┐             │
│   │Permissible│ │Permissible│      │Permissible│ │Permissible│             │
│   │  d=0.1   │ │  d=0.3   │      │  d=0.2   │ │  d=0.5   │             │
│   └──────────┘  └──────────┘      └──────────┘  └──────────┘             │
│                                                                             │
│   Key: Lower distortion d = better approximation guarantee                  │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Algorithm Registry (Per Structure)

Each structure type has associated algorithms:

```rust
/// Algorithm registry entry
pub struct StructureAlgorithms {
    /// The structure type
    structure: StructureType,

    /// Available algorithms with complexity
    algorithms: Vec<AlgorithmEntry>,
}

pub struct AlgorithmEntry {
    /// Algorithm name
    name: String,

    /// Problem it solves (e.g., "shortest_path", "optimization")
    problem: ProblemType,

    /// Complexity model
    complexity: ComplexityModel,

    /// Requirements (e.g., "metric must satisfy triangle inequality")
    requirements: Vec<Requirement>,

    /// Implementation reference
    implementation: ImplementationRef,
}
```

### Example: TSP Algorithms by Structure

| Structure | Algorithm | Complexity | Approximation |
|-----------|-----------|------------|---------------|
| General graph | Brute force | O(n!) | Exact |
| General graph | Held-Karp | O(n² 2ⁿ) | Exact |
| Metric space | Christofides | O(n³) | 1.5x |
| Euclidean ℝ² | PTAS | O(n (log n)^O(1/ε)) | (1+ε)x |
| Tree metric | Greedy | O(n log n) | 2x |
| Bounded treewidth | DP | O(n · k^O(k)) | Exact |

**SRE's job**: Given a TSP instance, find the best structure it embeds into, then use the corresponding algorithm.

---

## Thermodynamic Compilation (v2 - Engineering Hardened)

This section addresses three critical engineering challenges identified during architecture review, grounded in research from algorithmic information theory, portfolio solving, and graph kernels.

### Challenge 1: The Subgraph Isomorphism Trap

**Problem**: Naively checking "Does structure S embed into computation C?" is [subgraph isomorphism](https://en.wikipedia.org/wiki/Subgraph_isomorphism_problem) — NP-complete. If we try every structure, compilation explodes from milliseconds to minutes.

**Solution**: Hierarchical Filtering with [Graph Kernels](https://arxiv.org/abs/2405.07497)

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                    HIERARCHICAL EMBEDDING FILTER                            │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  Stage 1: FINGERPRINT FILTER (< 1ms)                                       │
│  ├── Vertex count, edge count, degree sequence                             │
│  ├── Loop detection, accumulator pattern, DAG/tree shape                   │
│  ├── Algebraic properties: associative ops, commutative ops                │
│  └── Weisfeiler-Lehman color histogram (k=3 iterations)                    │
│                                                                             │
│  Stage 2: KERNEL SIMILARITY (< 10ms)                                       │
│  ├── Neighborhood subgraph pairwise distance kernel                        │
│  ├── Depth-based subgraph kernel                                           │
│  └── Threshold: Similarity > 0.7 to proceed                                │
│                                                                             │
│  Stage 3: PARALLEL PROBES (< 50ms total)                                   │
│  ├── Launch 5 cheap structural tests in parallel (rayon)                   │
│  ├── Kill any probe exceeding 10ms budget                                  │
│  └── Winner: First probe returning high compression gain                   │
│                                                                             │
│  Stage 4: FULL ISOMORPHISM (only for winners)                              │
│  └── VF2++ / Glasgow Solver for final verification                         │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

```rust
/// Fingerprint for fast structure filtering
pub struct StructureFingerprint {
    // Graph invariants (cheap to compute, O(n))
    pub vertex_count: u32,
    pub edge_count: u32,
    pub max_degree: u32,
    pub has_cycles: bool,
    pub is_dag: bool,
    pub estimated_treewidth: u32,  // Heuristic, not exact

    // Algebraic properties (detected via pattern matching)
    pub has_associative_op: bool,
    pub has_commutative_op: bool,
    pub has_identity_element: bool,
    pub has_inverse_elements: bool,

    // Weisfeiler-Lehman color histogram
    pub wl_colors: [u32; 64],  // Fixed-size histogram
}

impl StructureFingerprint {
    /// Fast compatibility check - rules out impossible matches
    pub fn compatible_with(&self, structure: StructureType) -> bool {
        match structure {
            StructureType::Group => {
                self.has_associative_op && self.has_identity_element && self.has_inverse_elements
            }
            StructureType::Monoid => {
                self.has_associative_op && self.has_identity_element
            }
            StructureType::Tree => {
                !self.has_cycles && self.estimated_treewidth <= 1
            }
            StructureType::BoundedTreewidth(k) => {
                self.estimated_treewidth <= k
            }
            // ... other structure types
            _ => true  // Don't filter if we don't know
        }
    }
}
```

Reference: [Fast Subgraph Isomorphism Detection](https://www.dfki.de/fileadmin/user_upload/import/5683_Weber2011-Fast_Subgraph_Isomorphism_Detection_for_Graph-Based_Retrieval.pdf)

### Challenge 2: Approximation Semantics

**Problem**: If MAE silently transforms exact TSP to Christofides (1.5x approximation), the compiler has introduced a **semantic bug**.

**Solution**: Explicit Approximation Typing

```rust
/// Semantic preservation levels
pub enum SemanticMode {
    /// Distortion MUST be 0. Default mode.
    Exact,

    /// User has explicitly opted in to approximation.
    Approximate { max_distortion: f64 },
}

/// Approximation is ILLEGAL by default
impl SRE {
    pub fn find_representations(
        &self,
        computation: &Computation,
        mode: SemanticMode,
    ) -> Vec<Representation> {
        let max_distortion = match mode {
            SemanticMode::Exact => 0.0,  // No approximation allowed!
            SemanticMode::Approximate { max_distortion } => max_distortion,
        };

        // Only return embeddings within allowed distortion
        self.embedders.iter()
            .filter_map(|(s, e)| e.try_embed(computation))
            .filter(|emb| emb.distortion <= max_distortion)
            .collect()
    }
}
```

**Loom syntax for opting in**:

```loom
-- Exact mode (default): compiler CANNOT use approximations
fun solve_tsp(graph: Graph) -> Tour = ...

-- Approximate mode: user explicitly allows
#[allow(approximation(max_distortion = 1.5))]
fun solve_tsp_fast(graph: Graph) -> Approx<Tour> = ...

-- Compilation flag for whole-program approximation
-- loomc --profile=approximate myprogram.loom
```

**Critical invariant**: Without explicit opt-in, `distortion = 0` is enforced. The type system tracks approximation.

### Challenge 3: Computable Distortion Metrics

**Problem**: KL divergence and Kolmogorov complexity are uncomputable for arbitrary programs. We need practical proxies.

**Solution**: Compression-Based Metrics ([MDL Principle](https://en.wikipedia.org/wiki/Minimum_description_length))

The [Minimum Description Length](https://homepages.cwi.nl/~pdg/ftp/mdlintro.pdf) principle states: the best model minimizes `Length(Model) + Length(Data | Model)`. For compilation:

```
Best embedding minimizes:
  Description(Structure) + Description(Computation | Structure)
       ↑                           ↑
   Embedding cost            Residual noise
```

**Practical implementation**:

```rust
/// Compression-based distortion (computable!)
pub struct CompressionDistortion;

impl CompressionDistortion {
    /// Compression ratio as MDL approximation
    ///
    /// Based on: Cilibrasi & Vitányi, "Clustering by Compression"
    /// Uses Normalized Compression Distance (NCD) as Kolmogorov proxy
    pub fn compute_gain(original: &PCG, embedded: &PCG, adapter: &AdapterCode) -> f64 {
        let original_complexity = Self::syntactic_complexity(original);
        let embedded_complexity = Self::syntactic_complexity(embedded);
        let adapter_complexity = Self::syntactic_complexity_code(adapter);

        // Compression gain: how much simpler is the embedding?
        original_complexity as f64 / (embedded_complexity + adapter_complexity) as f64
    }

    /// Syntactic complexity = nodes + edges + variables
    /// Proxy for Kolmogorov complexity (polynomial time!)
    fn syntactic_complexity(pcg: &PCG) -> u32 {
        pcg.node_count() + pcg.edge_count() + pcg.variable_count()
    }

    /// For adapter/glue code
    fn syntactic_complexity_code(code: &AdapterCode) -> u32 {
        code.instruction_count() + code.temporary_count()
    }
}

/// Decision rule: Use embedding if Gain > 1.0
impl EmbeddingDecision {
    pub fn should_embed(gain: f64) -> bool {
        gain > 1.0  // Embedding simplifies the program
    }
}
```

**Reference**: [Normalized Compression Distance](https://www.researchgate.net/publication/224264389_Compression-Based_Similarity) (Cilibrasi & Vitányi)

### Portfolio Probing Strategy

Based on [parallel portfolio SAT solving](https://link.springer.com/chapter/10.1007/978-3-642-02658-4_60):

```rust
/// Parallel structure probing with timeout
pub struct PortfolioProber {
    /// Maximum time per probe
    probe_timeout: Duration,  // 10ms

    /// Maximum total time
    total_timeout: Duration,  // 50ms

    /// Probes to run in parallel
    probes: Vec<Box<dyn StructureProbe>>,
}

impl PortfolioProber {
    /// Run all probes in parallel, return first high-gain winner
    pub fn probe_parallel(&self, computation: &Computation) -> Option<ProbeResult> {
        use rayon::prelude::*;

        self.probes.par_iter()
            .filter_map(|probe| {
                // Each probe has individual timeout
                timeout(self.probe_timeout, || probe.probe(computation))
                    .ok()
                    .flatten()
            })
            .filter(|result| result.compression_gain > 1.0)
            .max_by(|a, b| a.compression_gain.partial_cmp(&b.compression_gain).unwrap())
    }
}

/// Individual structure probe
trait StructureProbe: Send + Sync {
    /// Quick check for a specific structure type
    fn probe(&self, computation: &Computation) -> Option<ProbeResult>;
}

/// Example probes (all < 10ms)
struct MonoidProbe;      // Check for associativity via random sampling
struct TreeProbe;        // Check connectivity + acyclicity
struct LinearProbe;      // Check superposition principle on sample inputs
struct MetricProbe;      // Check triangle inequality on sample distances
struct SymmetryProbe;    // Detect automorphism groups
```

### Thermodynamic Interpretation

Building on [Landauer's principle](https://en.wikipedia.org/wiki/Landauer's_principle) and reversible computation:

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                 COMPILATION AS THERMODYNAMIC PROCESS                        │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  SOURCE CODE          →   OPTIMIZED CODE                                    │
│  High Entropy              Low Entropy                                      │
│  (Many instructions)       (Compressed structure)                           │
│                                                                             │
│  The optimization process REDUCES ENTROPY:                                  │
│  • Factoring common subexpressions                                          │
│  • Detecting algebraic structure                                            │
│  • Replacing loops with closed forms                                        │
│                                                                             │
│  By Landauer's principle, this releases "energy" (computational savings)    │
│  Irreversible optimizations = information erased = energy dissipated        │
│                                                                             │
│  METRIC: Entropy Reduction = Compression Gain                               │
│          ΔS = log(original_complexity) - log(embedded_complexity)           │
│                                                                             │
│  DECISION: Accept embedding if ΔS > 0 (entropy decreases)                   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

**Connection to e-graphs**: [E-graphs already compress](https://blog.sigplan.org/2021/04/06/equality-saturation-with-egg/) — they represent exponentially many equivalent terms in polynomial space via term sharing. The e-graph size growth IS a measure of the computation's inherent entropy.

---

## Information-Theoretic Foundation (Refined)

### Distortion as Compression Loss

```
Original computation C has syntactic complexity K(C)

Embedding φ: C → S with adapter A

Compression Gain = K(C) / (K(S) + K(A))

If Gain > 1.0: Embedding is beneficial (simplifies program)
If Gain ≈ 1.0: Neutral (no benefit, no harm)
If Gain < 1.0: Harmful (embedding adds complexity)
```

### Free Energy Formulation

The optimal representation minimizes:

```
F = E[Algorithm_Cost] - T · S[Representation_Entropy]
  = Expected runtime + Embedding complexity
```

At high "temperature" T: prefer simple embeddings (high entropy)
At low "temperature" T: prefer exact algorithms (low energy)

---

## SRE API

```rust
// src/sre/mod.rs

/// The Structural Representation Engine
pub struct SRE {
    /// Catalog of known structures
    structure_catalog: StructureCatalog,

    /// Embedding engines per structure type
    embedders: HashMap<StructureType, Box<dyn Embedder>>,

    /// Distortion analyzer
    distortion_analyzer: DistortionAnalyzer,

    /// Algorithm registry
    algorithm_registry: AlgorithmRegistry,
}

impl SRE {
    /// Find all permissible representations of a computation
    pub fn find_representations(
        &self,
        computation: &Computation,
        max_distortion: f64,
    ) -> Vec<Representation> {
        let mut results = Vec::new();

        for (structure_type, embedder) in &self.embedders {
            if let Some(embedding) = embedder.try_embed(computation) {
                let distortion = self.distortion_analyzer.compute(&embedding);

                if distortion <= max_distortion {
                    results.push(Representation {
                        structure: *structure_type,
                        embedding,
                        distortion,
                        available_algorithms: self.algorithm_registry.get(*structure_type),
                    });
                }
            }
        }

        results
    }

    /// Find the optimal representation for a given problem
    pub fn find_optimal(
        &self,
        computation: &Computation,
        problem: ProblemType,
        input_size_estimate: u64,
    ) -> Option<OptimalRepresentation> {
        let reps = self.find_representations(computation, f64::INFINITY);

        reps.into_iter()
            .filter_map(|rep| {
                // Find best algorithm for this structure + problem
                let algo = self.algorithm_registry
                    .best_for(&rep.structure, &problem, input_size_estimate)?;

                // Compute total cost: embedding distortion + algorithm cost
                let total_cost = self.compute_total_cost(&rep, &algo, input_size_estimate);

                Some(OptimalRepresentation {
                    representation: rep,
                    algorithm: algo,
                    total_cost,
                    approximation_factor: self.approximation_from_distortion(rep.distortion),
                })
            })
            .min_by(|a, b| a.total_cost.partial_cmp(&b.total_cost).unwrap())
    }

    /// Check if two representations are equivalent
    pub fn are_equivalent(&self, r1: &Representation, r2: &Representation) -> bool {
        // Check for isomorphism between the embedded structures
        self.check_isomorphism(&r1.embedding, &r2.embedding)
    }
}

/// Result of finding optimal representation
pub struct OptimalRepresentation {
    pub representation: Representation,
    pub algorithm: AlgorithmEntry,
    pub total_cost: f64,
    pub approximation_factor: f64,
}

/// A specific representation of a computation
pub struct Representation {
    pub structure: StructureType,
    pub embedding: Embedding,
    pub distortion: f64,
    pub available_algorithms: Vec<AlgorithmEntry>,
}
```

---

## MAE Integration

MAE uses SRE in production mode:

```rust
// src/mae/pipeline.rs

impl MAEPipeline {
    pub fn optimize(&mut self, pcg: PCG) -> Result<PCG, MAEError> {
        // 1. Use SRE to find best representation
        let optimal = self.sre.find_optimal(
            &pcg.to_computation(),
            self.detect_problem_type(&pcg),
            self.estimate_input_size(&pcg),
        ).ok_or(MAEError::NoPermissibleRepresentation)?;

        // 2. Apply embedding transformation
        let embedded = self.apply_embedding(&pcg, &optimal.representation.embedding);

        // 3. Use the optimal algorithm
        let optimized = self.apply_algorithm(&embedded, &optimal.algorithm);

        // 4. Report approximation factor if applicable
        if optimal.approximation_factor > 1.0 {
            self.report.approximation_factor = Some(optimal.approximation_factor);
        }

        Ok(optimized)
    }
}
```

---

## LoomLab Integration

LoomLab uses SRE in discovery mode:

```rust
// src/loomlab/explorer.rs

impl LoomLabExplorer {
    pub fn explore(&mut self, problem: &Problem) -> Vec<Discovery> {
        let mut discoveries = Vec::new();

        // 1. Try ALL structure types, not just known good ones
        for structure_type in StructureType::all() {
            // 2. Attempt embedding (may fail or have high distortion)
            if let Some(embedding) = self.sre.embedders[&structure_type]
                .try_embed_experimental(&problem.computation)
            {
                let distortion = self.sre.distortion_analyzer.compute(&embedding);

                // 3. Even high-distortion embeddings are interesting
                //    They might reveal structure we didn't know about
                discoveries.push(Discovery::NewEmbedding {
                    structure: structure_type,
                    distortion,
                    embedding,
                });

                // 4. If distortion is low, this is a NEW useful representation
                if distortion < self.novelty_threshold
                    && !self.known_good_embeddings.contains(&(problem.type_, structure_type))
                {
                    discoveries.push(Discovery::NovelRepresentation {
                        problem_type: problem.type_,
                        structure: structure_type,
                        distortion,
                        should_add_to_catalog: true,
                    });
                }
            }
        }

        // 5. Try to synthesize NEW structure types
        if let Some(new_structure) = self.synthesize_structure(&problem.computation) {
            discoveries.push(Discovery::NewStructureType(new_structure));
        }

        discoveries
    }
}
```

---

## Parallel Development Strategy

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                    PARALLEL DEVELOPMENT WORKFLOW                            │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│                         ┌─────────────────┐                                 │
│                         │      SRE        │                                 │
│                         │ (Shared Core)   │                                 │
│                         └────────┬────────┘                                 │
│                                  │                                          │
│               ┌──────────────────┼──────────────────┐                       │
│               │                  │                  │                       │
│               ▼                  │                  ▼                       │
│       ┌─────────────┐            │          ┌─────────────┐                 │
│       │     MAE     │            │          │   LoomLab   │                 │
│       │ (Production)│            │          │ (Discovery) │                 │
│       └──────┬──────┘            │          └──────┬──────┘                 │
│              │                   │                 │                        │
│              │    MAE hits wall: │                 │                        │
│              │    "No embedding" │                 │                        │
│              └───────────────────┼────────────────▶│                        │
│                                  │    LoomLab searches                      │
│                                  │    for new structure                     │
│              ┌───────────────────┼────────────────◀┘                        │
│              │    LoomLab finds: │                                          │
│              │    "New embedding"│                                          │
│              ▼                   │                                          │
│       ┌─────────────┐            │                                          │
│       │ SRE Catalog │◀───────────┘                                          │
│       │   Updated   │                                                       │
│       └─────────────┘                                                       │
│                                                                             │
│  The cycle:                                                                 │
│  1. MAE tries known structures → succeeds or fails                          │
│  2. On failure → LoomLab searches for new structures                        │
│  3. LoomLab discovers → adds to SRE catalog                                 │
│  4. MAE now has more options → repeat                                       │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

### When MAE Hits a Wall

| MAE Problem | LoomLab Response |
|-------------|------------------|
| No structure fits | Search structure space exhaustively |
| All embeddings have high distortion | Try composite structures |
| Best algorithm still too slow | Search for better algorithms in that structure |
| Unknown problem type | Classify problem, find analogous known problems |

### When LoomLab Hits a Wall

| LoomLab Problem | MAE Response |
|-----------------|--------------|
| Search space too large | Use MAE's catalog to prune |
| Can't verify embedding correctness | Use MAE's verified embeddings as training data |
| Don't know which structures are useful | Use MAE's cost model to rank |
| Synthesized structure has no algorithms | Use MAE to test algorithms from similar structures |

---

## Implementation Phases

### Phase 0: Core Infrastructure (Shared)
- [ ] StructureType enum with all known types
- [ ] StructureCatalog data structure
- [ ] Embedding trait and base types
- [ ] DistortionAnalyzer framework
- [ ] AlgorithmRegistry

### Phase 1A: MAE Basic Embedders
- [ ] Algebraic embedder (detect monoid/group structure)
- [ ] Order embedder (detect lattice/poset structure)
- [ ] Graph embedder (tree, DAG, bounded treewidth)

### Phase 1B: LoomLab Search Infrastructure
- [ ] Structure space enumeration
- [ ] Experimental embedding attempts
- [ ] Novelty detection

### Phase 2A: MAE Metric Embedders
- [ ] Euclidean embedding
- [ ] Tree metric embedding
- [ ] Hyperbolic embedding

### Phase 2B: LoomLab Structure Synthesis
- [ ] Composite structure generation
- [ ] Structure refinement from counterexamples

### Phase 3: Information-Theoretic Foundation
- [ ] KL divergence computation for embeddings
- [ ] Mutual information estimation
- [ ] Free energy optimization

### Phase 4: Cross-Pollination
- [ ] MAE → LoomLab: failure cases as search targets
- [ ] LoomLab → MAE: discoveries as new catalog entries
- [ ] Unified cost model

---

## Success Metrics

### SRE Core
- [ ] Can represent 10+ structure types
- [ ] Embedding distortion computation < 100ms
- [ ] Algorithm registry covers common problems

### MAE Integration
- [ ] Automatically selects correct structure for Euler 220
- [ ] TSP: detects metric structure, uses Christofides
- [ ] Reports approximation factor when using permissible representation

### LoomLab Integration
- [ ] Discovers at least 1 new useful embedding
- [ ] Successfully synthesizes composite structure
- [ ] Feeds discoveries back to MAE catalog

---

## Appendix: Research References

### Algorithmic Information Theory & MDL
- [Minimum Description Length](https://en.wikipedia.org/wiki/Minimum_description_length) - Model selection principle
- [Tutorial on MDL](https://homepages.cwi.nl/~pdg/ftp/mdlintro.pdf) - Grünwald, CWI
- [Algorithmic Information Theory](https://en.wikipedia.org/wiki/Algorithmic_information_theory) - Foundations
- [Normalized Compression Distance](https://www.researchgate.net/publication/224264389_Compression-Based_Similarity) - Cilibrasi & Vitányi

### Thermodynamic Computing
- [Landauer's Principle](https://en.wikipedia.org/wiki/Landauer's_principle) - Energy cost of information erasure
- [Notes on Landauer's Principle](https://www.cs.princeton.edu/courses/archive/fall06/cos576/papers/bennett03.pdf) - Bennett
- [Reversible Computing](https://en.wikipedia.org/wiki/Reversible_computing) - Zero-energy computation theory

### E-graphs and Equality Saturation
- [egg: Fast E-graphs](https://blog.sigplan.org/2021/04/06/equality-saturation-with-egg/) - Willsey et al., SIGPLAN
- [Equality Saturation](https://inst.eecs.berkeley.edu/~cs294-260/sp24/2024-03-04-eqsat-paper) - Tate et al.
- [Guided Equality Saturation](https://goens.org/publications/koehler-popl-24/popl24.pdf) - POPL 2024

### Subgraph Isomorphism & Graph Kernels
- [Subgraph Isomorphism Problem](https://en.wikipedia.org/wiki/Subgraph_isomorphism_problem) - NP-completeness
- [Graph Kernels for Subgraph Counting](https://arxiv.org/abs/2405.07497) - 2024
- [Fast Subgraph Isomorphism Detection](https://www.dfki.de/fileadmin/user_upload/import/5683_Weber2011-Fast_Subgraph_Isomorphism_Detection_for_Graph-Based_Retrieval.pdf) - Weber et al.
- [Weisfeiler-Lehman Kernel](http://jmlr.org/papers/volume24/22-0240/22-0240.pdf) - JMLR 2023

### Portfolio Solving
- [Concurrent Portfolio SMT](https://link.springer.com/chapter/10.1007/978-3-642-02658-4_60) - Z3 parallel
- [Automatic Portfolio Construction](https://www.sciencedirect.com/science/article/pii/S0004370216300625) - AIJ 2017
- [SATenstein](https://www.sciencedirect.com/science/article/pii/S0004370215001678) - Automated solver construction

### Compiler Optimization
- [Compiler Optimizations via Compression](https://link.springer.com/chapter/10.1007/11596110_9) - Dietz & Mattox
- [Code Similarity via Compression](https://ceur-ws.org/Vol-2508/paper-pri.pdf) - CEUR 2019

---

## Appendix: Sheaf-Theoretic Interpretation (Advanced)

The SRE architecture has deep structural analogies to algebraic geometry. This section is for future reference when we need more sophisticated obstruction analysis.

### Core Analogies

| Algebraic Geometry | SRE |
|-------------------|-----|
| Sheaf O_X(U) = functions on U | Affinity(subgraph) = compatible structures |
| Restriction maps | Subgraph inheritance of properties |
| Gluing axiom | "If all subgraphs are monoids, whole is monoid" |
| H⁰(X,F) = global sections | Successful global embeddings |
| H¹(X,F) = obstruction | WHY embedding fails (adapter cost) |
| Fiber f⁻¹(y) | Algorithms available for structure y |
| Generic fiber (smooth) | Normal case algorithms |
| Special fiber (degenerate) | Edge cases needing special handling |

### Čech-Style Obstruction Analysis

Cover the PCG with overlapping patches, compute local structures, measure disagreement:

```rust
pub struct CechObstruction {
    patches: Vec<PCGSubgraph>,
    local_structures: HashMap<PatchId, Vec<StructureType>>,
    disagreements: Vec<(PatchId, PatchId, ObstructionType)>,
}

impl CechObstruction {
    /// H⁰ = structures that work on ALL patches
    pub fn global_structures(&self) -> Vec<StructureType> {
        self.local_structures.values()
            .reduce(|a, b| a.intersection(b))
            .unwrap_or_default()
    }

    /// H¹ = adapter cost (how much glue code needed)
    pub fn obstruction_class(&self) -> f64 {
        self.disagreements.iter()
            .map(|(_, _, obs)| obs.complexity())
            .sum()
    }
}
```

### Why This Matters

- **Obstruction tracking**: When embedding fails, the cohomology class tells us WHAT blocks it
- **Fiber products**: When two structures partially apply, their fiber product may be the right composite
- **Deformation theory**: LoomLab exploration = "can I continuously deform toward better structure?"

This provides a principled framework for understanding when local pattern matches fail to globalize.

---

## Changelog

### v2 (Thermodynamic Hardening)
- Added hierarchical embedding filter to address subgraph isomorphism complexity
- Added explicit approximation typing with `SemanticMode::Exact` as default
- Replaced KL divergence with computable compression-based metrics
- Added portfolio probing with timeout-based parallel structure detection
- Added Weisfeiler-Lehman fingerprinting for fast pre-filtering
- Integrated research references from algorithmic information theory

// docs\PHASE_22_INTEGRATED_THERMODYNAMIC_OPTIMIZER.md
**Status**: Planning (Deep Research Phase)
**Authors**: Reginald (Systems/Math), Claude (Implementation)
**Dependencies**: Phase 19 (E-Graph), Phase 20 (HOF Optimization)

## Executive Summary

This document describes the architectural unification of Loom's three optimization systems:
1. **E-Graphs** (equality saturation) - explores the solution space
2. **Matroids** (order-invariant) - O(n log n) provably optimal extraction
3. **Greedoids** (order-sensitive) - O(n²) near-optimal extraction

The key insight: **The e-graph is a set-valued relation representing the solution space. The matroid/greedoid structure is the TOPOLOGY of that space. Extraction is the collapse function.**

We are not building parallel systems. We are building **layered intelligence**.

---

## 1. Theoretical Foundation

### 1.1 The Thermodynamic Metaphor

| Compiler Phase | Thermodynamic Analog | Entropy State |
|----------------|---------------------|---------------|
| Parsing | Symmetry breaking (text → tree) | Low → Structured |
| Saturation | Symmetry restoration (superposition) | **High** (many equivalents) |
| Structure Detection | Crystal structure identification | Topology emerges |
| Extraction | Freezing / Crystallization | High → **Low** (single expression) |

**Phase Transition**: When `StructuralProperties::analyze()` returns `Matroid`, the graph has **crystallized**. We don't search; we traverse the lattice.

### 1.2 Complexity Landscape

The e-graph extraction problem has different complexity depending on structure:

| Structure Type | Detection | Extraction Complexity | Optimality |
|----------------|-----------|----------------------|------------|
| **Tree** (no sharing) | Parent count = 1 | O(n) | Optimal |
| **Partition Matroid** | Independent e-classes | O(n log n) | **Provably Optimal** |
| **Low Treewidth** (≤10) | Graph decomposition | 2^O(w²)·poly(n) | Optimal |
| **Moderate Treewidth** (10-50) | Approximation | ILP-ACyc or SmoothE | Near-optimal |
| **General DAG** | High treewidth, cycles | NP-hard | Heuristic/SmoothE |

### 1.3 Critical Insight: Treewidth vs Greedoid are ORTHOGONAL

**From Claude Deep Research Report**: Treewidth and greedoid structure are *orthogonal* concepts:

- **Treewidth**: Measures *graph structure*—how "tree-like" the DAG is
- **Greedoid**: Measures *set-system structure*—whether exchange property holds

An e-graph can have:
- Low treewidth AND no greedoid structure → use treewidth DP
- High treewidth AND antimatroid structure → still NP-hard for optimal extraction
- Low treewidth AND partition matroid → extra fast (both structures help)

**Implication**: Focus on **treewidth** for extraction dispatch. Use **greedoid analysis** to understand *why* greedy heuristics perform well in practice, not to select extraction strategy.

**Key Result** (arXiv:2408.17042): Optimal extraction is parameterized by **treewidth**. Simplification rules can reduce treewidth by 40-80% in practice.

### 1.4 Antimatroid Detection from Transformation Metadata

**Key finding**: Precedence DAG → antimatroid structure automatically!

```python
def is_antimatroid_from_precedence(transforms, requires):
    """
    If transformations have DAG prerequisites (no cycles),
    the set of "valid prefixes" forms an antimatroid.

    Reason: downward-closed sets are closed under union.
    """
    G = build_dag(transforms, requires)

    if has_cycle(G):
        return False, "Cyclic dependencies → not antimatroid"

    # For DAG-induced set system, antimatroid structure is automatic
    return True, "Precedence DAG induces antimatroid structure"
```

This allows polynomial-time detection: O(n·|F|) via union-closure test.

### 1.5 NP-Hardness Proof Sketch

The extraction problem reduces from **Minimum Set Cover**:
- E-classes ↔ Universe elements
- E-nodes ↔ Sets that cover elements
- Extracting root ↔ Covering all elements

This proves DAG extraction is NP-hard. Tree extraction remains polynomial.

---

## 2. Architecture

### 2.1 Module Structure

```
src/egraph/
├── structure.rs          # The Surveyor (structure detection)
├── treewidth.rs          # Treewidth computation and simplification
├── extractors/
│   ├── mod.rs            # Dispatcher
│   ├── tree.rs           # O(n) tree extraction
│   ├── matroid.rs        # O(n log n) partition matroid
│   ├── treewidth.rs      # 2^O(w²) parameterized algorithm
│   ├── ilp_acyc.rs       # Mike He's ILP-ACyc with Tseitin encoding
│   ├── smoothe.rs        # SmoothE differentiable extraction (GPU)
│   └── heuristic.rs      # egg-style bottom-up (fallback)
├── certificates.rs       # Optimality certificates
└── metrics.rs            # Entropy tracking, phase transition detection
```

### 2.2 The Surveyor (`structure.rs`)

```rust
/// Structural properties of the extraction problem
#[derive(Debug, Clone)]
pub struct StructuralProperties {
    /// Does the e-graph have cycles?
    pub has_cycles: bool,

    /// Maximum sharing depth (how many e-classes share an e-node)
    pub max_sharing_depth: usize,

    /// Treewidth of the extraction graph (key complexity parameter)
    pub treewidth: usize,

    /// Independent partitions (connected components)
    pub partitions: Vec<Vec<Id>>,

    /// Classified structure type
    pub structure_type: StructureType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StructureType {
    /// No sharing - pure tree, O(n) extraction
    Tree,

    /// Independent choices (partition matroid), O(n log n) optimal
    Matroid,

    /// Low treewidth (≤10) - parameterized algorithm tractable
    LowTreewidth { width: usize },

    /// Moderate treewidth (10-50) - ILP-ACyc viable
    ModerateTreewidth { width: usize },

    /// High treewidth (>50) or large graph - SmoothE or heuristic
    GeneralGraph,
}

// Note: Greedoid structure is ORTHOGONAL to dispatch.
// It explains why greedy works well, not which extractor to use.

impl StructuralProperties {
    /// O(n) structure detection algorithm (DeepSeek refinement)
    ///
    /// Key insight: Partition matroid detection is simpler than general matroid testing.
    /// We only need two O(n) checks:
    /// 1. Parent count: if any e-node has parents in >1 e-class → NOT matroid
    /// 2. Acyclicity: Tarjan's SCC on e-class graph
    ///
    /// If both pass → forest of disjoint expression trees → partition matroid
    pub fn analyze(egraph: &EGraph<LoomLang, LoomAnalysis>) -> Self {
        // 1. Detect cycles (Tarjan's SCC) - O(V+E)
        let has_cycles = Self::detect_cycles(egraph);

        // 2. Compute sharing (parent count per e-node)
        let max_sharing_depth = Self::compute_sharing(egraph);

        // 3. Apply simplification rules (reduce treewidth)
        let simplified = Self::simplify(egraph);

        // 4. Compute treewidth
        let treewidth = Self::compute_treewidth(&simplified);

        // 5. Detect partitions (connected components)
        let partitions = Self::find_partitions(egraph);

        // 6. Classify
        let structure_type = Self::classify(
            has_cycles,
            max_sharing_depth,
            treewidth,
            &partitions
        );

        Self {
            has_cycles,
            max_sharing_depth,
            treewidth,
            partitions,
            structure_type,
        }
    }

    fn classify(
        has_cycles: bool,
        sharing: usize,
        treewidth: usize,
        partitions: &[Vec<Id>],
    ) -> StructureType {
        // No sharing at all → Tree
        if sharing == 0 {
            return StructureType::Tree;
        }

        // No cross-partition sharing → Matroid
        if !has_cycles && Self::partitions_independent(partitions) {
            return StructureType::Matroid;
        }

        // Low treewidth → Parameterized algorithm (guaranteed optimal)
        if treewidth <= 10 {
            return StructureType::LowTreewidth { width: treewidth };
        }

        // Moderate treewidth → ILP-ACyc viable
        if treewidth <= 50 {
            return StructureType::ModerateTreewidth { width: treewidth };
        }

        // High treewidth → SmoothE or heuristic
        StructureType::GeneralGraph
    }
}
```

### 2.3 The Dispatcher

```rust
/// Extract optimal expression based on detected structure
pub fn extract(
    egraph: &EGraph<LoomLang, LoomAnalysis>,
    root: Id,
    mode: ExtractionMode,
) -> RecExpr<LoomLang> {
    let structure = StructuralProperties::analyze(egraph);

    // Log structure for diagnostics
    if std::env::var("LOOM_DEBUG_STRUCTURE").is_ok() {
        eprintln!("[structure] Type: {:?}, Treewidth: {}",
            structure.structure_type, structure.treewidth);
    }

    match (structure.structure_type, mode) {
        // Fast path: Tree structure - O(n) DP
        (StructureType::Tree, _) => {
            TreeExtractor::extract(egraph, root)
        }

        // Optimal path: Partition Matroid - O(n log n) greedy
        (StructureType::Matroid, _) => {
            MatroidExtractor::extract(egraph, root)
        }

        // Parameterized path: Low treewidth - 2^O(w²)·poly(n) optimal
        (StructureType::LowTreewidth { width }, _) => {
            TreewidthExtractor::extract(egraph, root, width)
        }

        // Moderate treewidth: ILP-ACyc (Mike He EGRAPHS 2023)
        // ~3× faster than ILP-Topo via explicit cycle constraints
        (StructureType::ModerateTreewidth { width }, ExtractionMode::Optimal) => {
            // Warm-start with heuristic for faster convergence
            let heuristic = HeuristicExtractor::extract(egraph, root);
            ILPAcycExtractor::extract_with_hint(egraph, root, &heuristic)
        }

        // General graph: SmoothE (ASPLOS 2025 Best Paper)
        // Differentiable extraction, 8-37× faster than ILP
        (StructureType::GeneralGraph, ExtractionMode::Optimal) => {
            if egraph.total_size() < 10000 {
                // SmoothE: GPU-accelerated differentiable extraction
                SmoothEExtractor::extract(egraph, root)
            } else {
                // Very large graphs: heuristic only
                HeuristicExtractor::extract(egraph, root)
            }
        }

        // Fast mode for JIT: always use heuristic
        (_, ExtractionMode::Fast) => {
            HeuristicExtractor::extract(egraph, root)
        }

        // Moderate treewidth + Fast mode
        (StructureType::ModerateTreewidth { .. }, ExtractionMode::Fast) => {
            HeuristicExtractor::extract(egraph, root)
        }
    }
}
```

---

### 2.4 Structure Detection Decision Table (DeepSeek)

| Detection Goal | Algorithm | Complexity | Result Interpretation |
|----------------|-----------|------------|----------------------|
| **Detect Sharing** | For each e-node, count parent e-classes | O(n) | If any e-node has >1 parent class → NOT matroid |
| **Detect Cycles** | Tarjan's SCC on e-class graph | O(V+E) | Cycles → interdependent choices (Greedoid/General) |
| **Verify Partition** | Check: no sharing AND acyclic | O(n) | Both pass → **Partition Matroid** (greedy optimal) |
| **Compute Treewidth** | Tree decomposition | O(n²) typical | w ≤ 10 → parameterized algorithm tractable |

**Key Insight**: Edmonds algorithm for general matroid partitioning is overkill. Simple sharing/acyclicity checks are O(n) and sufficient for our use case.

---

## 3. The Matroid Extractor

When structure is `Matroid`, extraction is **provably optimal** in O(n log n).

```rust
/// O(n log n) optimal extraction for partition matroid structure
pub struct MatroidExtractor;

impl MatroidExtractor {
    pub fn extract(
        egraph: &EGraph<LoomLang, LoomAnalysis>,
        root: Id,
    ) -> RecExpr<LoomLang> {
        // 1. Sort e-nodes in each e-class by cost (descending value)
        let mut sorted_classes: HashMap<Id, Vec<(usize, f64)>> = HashMap::new();

        for class in egraph.classes() {
            let mut nodes: Vec<_> = class.nodes.iter()
                .enumerate()
                .map(|(idx, node)| (idx, Self::node_cost(node, egraph)))
                .collect();

            // Sort by cost (ascending = prefer lower cost)
            nodes.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
            sorted_classes.insert(class.id, nodes);
        }

        // 2. Greedy selection: pick best from each class
        // Because structure is matroid, this is OPTIMAL
        let mut expr = RecExpr::default();
        Self::extract_rec(egraph, root, &sorted_classes, &mut expr, &mut HashMap::new());

        expr
    }

    fn extract_rec(
        egraph: &EGraph<LoomLang, LoomAnalysis>,
        eclass: Id,
        sorted: &HashMap<Id, Vec<(usize, f64)>>,
        expr: &mut RecExpr<LoomLang>,
        cache: &mut HashMap<Id, egg::Id>,
    ) -> egg::Id {
        if let Some(&id) = cache.get(&eclass) {
            return id;
        }

        let class = &egraph[eclass];

        // Pick the best (first in sorted order)
        let best_idx = sorted[&eclass][0].0;
        let best_node = &class.nodes[best_idx];

        // Recursively extract children
        let children: Vec<egg::Id> = best_node.children()
            .iter()
            .map(|child| Self::extract_rec(egraph, *child, sorted, expr, cache))
            .collect();

        // Build new node with remapped children
        let new_node = best_node.clone().map_children(|old| {
            children[best_node.children().iter().position(|c| *c == old).unwrap()]
        });

        let id = expr.add(new_node);
        cache.insert(eclass, id);
        id
    }
}
```

---

## 4. Entropy Metrics and Phase Transition Detection

### 4.1 Entropy Definition

```rust
/// Entropy of an e-class (measures choice uncertainty)
pub fn eclass_entropy(class: &EClass<LoomLang, LoomData>) -> f64 {
    let n = class.nodes.len();
    if n <= 1 {
        return 0.0; // No choice = no entropy
    }

    // Uniform distribution over n alternatives
    // H = log2(n) for uniform distribution
    (n as f64).log2()
}

/// Total e-graph entropy
pub fn egraph_entropy(egraph: &EGraph<LoomLang, LoomAnalysis>) -> f64 {
    egraph.classes()
        .map(|class| eclass_entropy(class))
        .sum()
}
```

### 4.2 Phase Transition Detection

```rust
/// Track entropy during saturation
pub struct SaturationMetrics {
    pub entropy_history: Vec<f64>,
    pub size_history: Vec<usize>,
    pub iteration: usize,
}

impl SaturationMetrics {
    /// Detect phase transition (entropy stabilization)
    pub fn detect_phase_transition(&self) -> Option<usize> {
        if self.entropy_history.len() < 3 {
            return None;
        }

        // Look for point where entropy derivative drops to near-zero
        for i in 2..self.entropy_history.len() {
            let d1 = self.entropy_history[i-1] - self.entropy_history[i-2];
            let d2 = self.entropy_history[i] - self.entropy_history[i-1];

            // Transition: rapid growth followed by stabilization
            if d1 > 1.0 && d2.abs() < 0.1 {
                return Some(i - 1);
            }
        }

        None
    }
}
```

---

## 5. MDL (Minimum Description Length) Integration

### 5.1 Description Length as Cost Function

```rust
/// MDL-based cost function
pub fn description_length(expr: &RecExpr<LoomLang>) -> usize {
    let mut dl = 0;

    for node in expr.as_ref() {
        dl += 1; // Node count
        dl += node.children().len(); // Edge count

        // Literal encoding cost
        match node {
            LoomLang::Int(n) => dl += int_bits(*n),
            LoomLang::Bool(_) => dl += 1,
            LoomLang::Var(s) => dl += s.len(),
            _ => {}
        }
    }

    dl
}

fn int_bits(n: i64) -> usize {
    if n == 0 { 1 } else { (64 - n.abs().leading_zeros()) as usize }
}
```

### 5.2 ILP Formulation for DAG Extraction (DeepSeek)

The full ILP formulation for optimal e-graph extraction:

| Component | Formulation |
|-----------|-------------|
| **Variables** | Binary `x_n` for each e-node. `x_n = 1` means node selected |
| **Per-Class Selection** | For each e-class C: **Σ_(n ∈ C) x_n = 1** (exactly one node per class) |
| **DAG Connectivity** | For selected e-node n with children c₁...cₖ: **x_n ≤ x_cᵢ** for each child |
| **Objective** | Minimize: **Σ_n (cost(n) · x_n)** |

**Practical Notes:**
- Use **Gurobi** or **Google OR-Tools CP-SAT** as solvers
- **Warm-start** with greedy solution for initial upper bound (significant speedup)
- Connectivity constraint prevents "dangling" nodes

### 5.3 ILP-ACyc Formulation (Mike He, EGRAPHS 2023)

**Key insight**: Instead of topological ordering, explicitly identify cycles and constrain them.

For a class cycle Ψ = (c₁, c₂, ..., c_L), define:
- **N^c_Ψ** = e-nodes in c that participate in cycles through Ψ

**ILP-ACyc Constraints** (Tseitin encoding for efficiency):

Introduce auxiliary variables v^c_Ψ for each e-class in each cycle:

```
v^c_Ψ ↔ ∧_{n ∈ N^c_Ψ} ¬w_n  (v true iff no cycle-participating nodes selected)

Acyclic constraint: Σ_{c ∈ Ψ} v^c_Ψ ≥ 1  (at least one class breaks cycle)
```

**Complexity**: O(n + α(G)) variables, O(nk + d·α(G)) constraints
where α(G) = cycle complexity, typically small in practice.

**Result**: ~3× faster than ILP-Topo (topological ordering approach).

### 5.4 SmoothE: Differentiable Extraction (ASPLOS 2025 Best Paper)

**Core idea**: Relax discrete selection to continuous probabilities, use gradient descent.

```python
def smoothe_extraction(egraph, num_seeds=10, max_iters=1000):
    for seed in range(num_seeds):
        theta = initialize_random(egraph)
        optimizer = Adam(theta, lr=0.01)

        for iter in range(max_iters):
            # Softmax probabilities (exactly-one constraint)
            probs = softmax(theta / temperature)

            # Expected cost (differentiable)
            expected_cost = sum(c_i * probs[i] for i in nodes)

            # Acyclicity via matrix exponential
            adj_matrix = build_soft_adjacency(probs, egraph)
            cycle_penalty = tr(matrix_exp(adj_matrix)) - n

            loss = expected_cost + lambda * cycle_penalty
            loss.backward()
            optimizer.step()
            temperature *= 0.99  # Anneal

        solution = sample_discrete(theta)
        if is_valid(solution) and cost(solution) < best_cost:
            best_solution = solution

    return best_solution
```

**Key innovations**:
1. Matrix exponential: tr(e^A) - n = 0 ⟺ A is acyclic
2. GPU acceleration via batch operations on sparse matrices
3. Anytime property: can sample discrete solutions at any point

**Performance**: 8-37× faster than ILP with comparable quality.

### 5.5 MDL as ILP Objective

For ASP/ILP extraction, use description length as the objective:

```prolog
% ASP formulation with MDL cost
#minimize {
    1, node, E, I : sel(E, I);           % Node cost
    1, edge, E, I, C : sel(E, I), child(E, I, C);  % Edge cost
    B, literal, E, I : sel(E, I), literal_bits(E, I, B)  % Literal cost
}.
```

---

## 6. Connection to Inductive Logic Programming

### 6.1 E-Graph Extraction as Hypothesis Search

| ILP Concept | E-Graph Analog |
|-------------|----------------|
| Background Knowledge (B) | Rewrite rules, language semantics |
| Positive Examples (E+) | Root expression must be extractable |
| Hypothesis (H) | Extracted expression |
| Hypothesis Constraints | Matroid/greedoid structure |

### 6.2 Learning from Failures

Popper's generate-test-constrain loop maps to extraction:

1. **Generate**: Propose an extraction (select e-nodes)
2. **Test**: Check DAG validity and cost
3. **Constrain**: Failed extractions prune the search space

Our `conflicts_with` in greedoid is exactly this constraint learning.

---

## 7. Implementation Plan (Revised per Reginald Ratification)

### Phase 22.1: Structure Detection ✅ COMPLETE

```
Tasks:
├── ✅ Implement StructuralProperties::analyze()
├── ✅ Implement cycle detection (Tarjan's SCC)
├── ✅ Implement sharing computation (via sharing.rs)
├── ✅ Implement partition detection (connected components)
├── ✅ Add structure classification
└── ✅ Implement ExtractionDispatcher

Location: src/egraph/structure.rs
```

### Phase 22.2: The Easy Wins (Priority 2) - IN PROGRESS

#### Phase 22.2a: TreeExtractor (O(n) DP)

```
Tasks:
├── Implement src/egraph/extractors/tree.rs
├── Logic: If all nodes have parent_count == 1, sum costs bottom-up
├── Wire into ExtractionDispatcher for StructureType::Tree
└── Test: verify O(n) complexity on tree-structured expressions

Metric: Same results as ParetoExtractor, 10x faster on trees
```

#### Phase 22.2b: MatroidExtractor (O(n log n) Greedy)

```
Tasks:
├── Implement src/egraph/extractors/matroid.rs
├── Logic: Sort e-class nodes by cost, pick best per class
├── For partition matroid: independence is trivial (1 per class)
├── Wire into ExtractionDispatcher for StructureType::Matroid
└── Benchmark: should be 10x faster on simple arithmetic

Metric: Same results as egg's extractor, 10x faster on matroid cases
```

### Phase 22.3: Topology Awareness (Priority 3) ✅ COMPLETE

#### Phase 22.3a: Simplification Rules ✅

```
Status: COMPLETE

Implemented src/egraph/simplification.rs with 5 reduction rules:
✅ 1. Leaf Pruning: Remove nodes with out-degree 0 (unless Root)
✅ 2. Chain Compression: Merge A→B where A.out_degree=1, B.in_degree=1
✅ 3. Twin Merging: If A,B have same children + same op, merge
✅ 4. Degree-1 Reduction: Eliminate degree-1 nodes by substitution
✅ 5. Dominator Collapse: If A dominates B in all paths, fuse

EGraphSimplifier is generic over Analysis type (works with both LoomAnalysis and ParetoAnalysis).
Simplification runs BEFORE treewidth estimation (kept separate per Reginald: observability).

Tests: 5 passed
```

#### Phase 22.3b: Dispatch Strategy (Reginald's Rulings) ✅

```
Status: COMPLETE

Rulings Applied:
1. TreewidthExtractor: CANCELLED - Use GreedoidExtractor instead
   (PhD thesis complexity, not bootstrap task)

2. Dispatch Strategy Updated:
   - Tree: TreeDP (O(n), optimal)
   - Matroid: MatroidGreedy (O(n log n), optimal for independent choices)
   - LowTreewidth (w ≤ 2): TreeDP (essentially tree-like)
   - LowTreewidth (w=3,4): Greedoid (handles dependencies via is_feasible_extension)
   - ModerateTreewidth: Greedoid (dependencies exist)
   - GeneralGraph: Heuristic (ParetoExtractor fallback)

3. HeuristicExtractor: Alias for ParetoExtractor
   (Reginald: don't write code twice)

Tests: 9 structure tests + 5 simplification tests pass
```

### Phase 22.4: Entropy Metrics (Priority 4 - DEFERRED)

```
Tasks:
├── Implement eclass_entropy(), egraph_entropy()
├── Add entropy_history to SaturationMetrics
├── Implement phase transition detection
└── Add CSV output for visualization

Status: Nice-to-have diagnostic, deferred until after 22.3
```

### Phase 22.5: ILP Extraction (Priority 5 - CONDITIONAL)

```
CONSTRAINT (Reginald): VETO on Gurobi / OR-Tools.
Cannot link heavy C++ solvers or require commercial licenses.

Options:
├── Use Pure Rust LP solver (minilp, microlp, good_lp with cbc disabled)
├── If no lightweight solver is adequate: SKIP ILP for Gen 1
└── Rely on Matroid (Fast) + Greedy (General)

Status: Only if pure-Rust crate found. Do not bloat build artifacts.
```

### Phase 22.6: SmoothE (INDEFINITELY DEFERRED)

```
CONSTRAINT (Reginald): No PyTorch dependency in bootstrap.

Status: Indefinitely deferred.
Future: If GPU available, consider SIMD approximation.
```

---

## 8. Certificate-Based Optimality (Claude Deep Research)

Instead of runtime exchange property testing (exponential), use **structural certificates**:

```rust
pub enum Certificate {
    Optimal(&'static str),
    Bounded { gap_percent: f64, reason: &'static str },
    Approximate { ratio: f64, reason: &'static str },
    Unknown,
}

pub fn certify_extraction(
    strategy: ExtractionStrategy,
    solution: &RecExpr<LoomLang>,
    egraph: &EGraph<LoomLang, LoomAnalysis>,
) -> Certificate {
    match strategy {
        ExtractionStrategy::TreeDP =>
            Certificate::Optimal("Tree structure DP is exact"),

        ExtractionStrategy::PartitionGreedy =>
            Certificate::Optimal("Partition matroid verified"),

        ExtractionStrategy::TreewidthDP(_) =>
            Certificate::Optimal("Treewidth DP is exact"),

        ExtractionStrategy::ILPAcyc { solved_optimally, gap } =>
            if solved_optimally {
                Certificate::Optimal("ILP solver proved optimality")
            } else {
                Certificate::Bounded { gap_percent: gap, reason: "ILP gap" }
            },

        ExtractionStrategy::SmoothE =>
            Certificate::Approximate {
                ratio: compute_greedy_ratio(solution, egraph),
                reason: "SmoothE vs greedy lower bound"
            },

        ExtractionStrategy::HeuristicFast =>
            Certificate::Unknown,
    }
}
```

**Key insight**: Structural properties (tree, partition, treewidth) give guaranteed optimality. For ILP/SmoothE, we can compute bounds or ratios.

---

## 9. Open Questions and Uncertainties

### 9.1 High Uncertainty (Research Gaps)

1. **Matroid Detection is Exponential** (Jensen & Korte 1982):
   - Testing if a set system is a matroid requires **exponential oracle queries**
   - Cannot naively "detect matroid structure"
   - **Mitigation**: Use forbidden minor tests (polynomial for graphic/binary/regular)
   - **Mitigation**: Structural heuristics (no sharing → tree → trivially matroid)

2. **Inapproximability** (Goharshady et al., OOPSLA 2024 Distinguished):
   - DAG extraction is inapproximable within **any constant factor**
   - Greedy gives no approximation guarantee
   - Justifies exact methods (ILP/ASP) for hard cases

3. **Thermodynamic Framing is Novel**:
   - **No prior work** connects e-graphs to statistical mechanics
   - Free-Energy Machine (Shen et al., Nature 2024) provides a template
   - Phase transition characterization unexplored
   - Entropy-based convergence metrics undefined

### 9.2 Medium Uncertainty

4. **Aegraph Hybrid**: Should we use Cranelift-style aegraph for JIT?
   - Single-pass rule application is faster
   - But sacrifices some optimization opportunities

5. **MDL as Treewidth Proxy**: Conjecture: low description length correlates with low treewidth.
   - Needs empirical validation
   - Could enable fast structure detection

6. **Antimatroid from Metadata**: Precedence DAG → antimatroid (Claude Deep Research confirms)
   - Currently stubbed in TransformationSequenceGreedoid
   - Implementation straightforward: check DAG acyclicity

### 9.3 Low Uncertainty (Well-Understood)

7. **NP-Hardness**: Confirmed via reduction from Set Cover
8. **Matroid Optimality**: Greedy is provably optimal for matroids
9. **Treewidth Algorithm**: 2^O(w²)·poly(n) is established
10. **Treewidth vs Greedoid Orthogonality**: Confirmed - focus on treewidth for dispatch

### 9.4 Open Research Directions (Claude Deep Research)

1. **Approximate greedoid detection**: Can we efficiently detect "ε-close to greedoid" structure?
2. **Thermodynamic treewidth**: Is there a connection between treewidth and entropy/phase transitions?
3. **Hybrid extraction**: Warm-start ILP with SmoothE solutions for best of both worlds
4. **Structure-preserving saturation**: Can rewrite rules preserve low-treewidth structure?

---

## 10. References

### Academic Papers

**E-Graph Foundations:**
1. Willsey et al. "egg: Fast and Extensible Equality Saturation." POPL 2021. *Distinguished Paper*
2. Zhang et al. "Better Together: Unifying Datalog and Equality Saturation." PLDI 2023
3. **Goharshady, Lam, Parreaux. "Fast and Optimal Extraction for Sparse Equality Graphs." OOPSLA 2024. *Distinguished Paper*** - Proves inapproximability, treewidth algorithm

**Matroid/Greedoid Theory:**
4. Jensen & Korte. "Complexity of Matroid Property Algorithms." SIAM J. Computing 1982 - Oracle complexity lower bounds
5. Korte & Lovász. "Mathematical Structures Underlying Greedy Algorithms." FCT 1981 - Introduces greedoids
6. Korte, Lovász, Schrader. *Greedoids*. Springer-Verlag 1991 - Comprehensive reference
7. Szeszlér 2021 - Found 30-year errors in greedoid optimality claims

**Thermodynamic Optimization:**
8. **Shen et al. "Free-Energy Machine." Nature Computational Science, Dec 2024** - F = E[L(x)] + (1/β)·KL(q||p)
9. Wang et al. "E-morphic." April 2025 - Simulated annealing for e-graph extraction

**Compiler Systems:**
10. Fallin. "ægraphs: Acyclic E-graphs." EGRAPHS 2023 - Cranelift integration (16% speedup)
11. Yang et al. "TenSAT." MLSys 2021 - ILP formulation, cycle filtering (10-1000x speedup)
12. VanHattum et al. "Diospyros." ASPLOS 2021 - DSP vectorization (3.1x speedup)
13. **Cai et al. "SmoothE: Differentiable E-Graph Extraction." ASPLOS 2025 *Best Paper*** - 8-37× over ILP
14. **He et al. "Improving Term Extraction with Acyclic Constraints." EGRAPHS 2023** - ILP-ACyc ~3× speedup

**MDL/Compression:**
15. Ellis et al. "DreamCoder." PLDI 2021
16. Bowers et al. "Stitch." POPL 2023 - 3-4 orders of magnitude faster compression

### Implementations

1. **Cranelift Aegraph RFC**: https://github.com/bytecodealliance/rfcs/blob/main/accepted/cranelift-egraph.md
2. **ASP for E-Graph Extraction**: https://www.philipzucker.com/asp-for-egraph-extraction/
3. **Popper GitHub**: https://github.com/logic-and-learning-lab/Popper
4. **ILASP Manual**: https://doc.ilasp.com/
5. **TenSAT GitHub**: https://github.com/uwplse/tensat

---

## 11. Decision Log

| Date | Decision | Rationale |
|------|----------|-----------|
| 2024-12-01 | Use treewidth as primary structure parameter | arXiv paper shows 2^O(w²) extraction |
| 2024-12-01 | Prioritize matroid extractor over ILP | O(n log n) handles 90% of simple code |
| 2024-12-01 | Use MDL for cost function | Unifies compression, cost, Kolmogorov |
| 2024-12-01 | Treewidth vs Greedoid orthogonal | Focus on treewidth for dispatch (Claude DR) |
| 2024-12-01 | ILP-ACyc over ILP-Topo | 3× faster via explicit cycle constraints |
| 2024-12-01 | SmoothE for large graphs | 8-37× faster than ILP, GPU-accelerated |
| 2024-12-01 | Min-degree heuristic for treewidth | Exact treewidth is NP-complete (Reginald) |
| 2024-12-01 | SIMD SmoothE for bootstrap | No PyTorch dependency in loomc (Reginald) |
| 2024-12-01 | Boltzmann saturation | Thermodynamic rule acceptance (Reginald) |
| 2024-12-01 | **Pruning over Re-seeding** | Preserves equivalence lattice (Claude vs Reginald) |
| 2024-12-01 | Grammar MDL deferred | Phase 23+ refinement, not essential for 22.1 |
| 2024-12-01 | **Treewidth threshold w ≤ 4** | 2^(w²) = 2^25 = 33M for w=5 is risky in hot path |
| 2024-12-01 | **VETO Gurobi/OR-Tools** | No heavy C++ solvers in bootstrap; pure Rust only |
| 2024-12-01 | **SmoothE indefinitely deferred** | No PyTorch dependency in bootstrap compiler |
| 2024-12-01 | Phase 22.1 complete | structure.rs with Surveyor + Dispatcher implemented |

---

## 12. Reginald's Systems Refinements (Accepted)

### 12.1 Heuristic Treewidth (Min-Degree)

Exact treewidth is NP-complete. Use min-degree elimination heuristic:

```rust
fn estimate_treewidth(egraph: &EGraph) -> usize {
    let mut graph = build_elimination_graph(egraph);
    let mut max_clique = 0;

    while !graph.is_empty() {
        // Pick node with minimum degree
        let min_node = graph.nodes().min_by_key(|n| graph.degree(n)).unwrap();

        // Connect neighbors (form clique)
        let neighbors: Vec<_> = graph.neighbors(min_node).collect();
        for i in 0..neighbors.len() {
            for j in i+1..neighbors.len() {
                graph.add_edge(neighbors[i], neighbors[j]);
            }
        }

        max_clique = max_clique.max(neighbors.len());
        graph.remove_node(min_node);
    }

    max_clique  // Upper bound on treewidth
}
```

**Safety**: If heuristic returns w=12 but real width is 10, we dispatch to expensive solver when we *maybe* could have used cheap one. Never the reverse.

### 12.2 Thermodynamic Saturation (Boltzmann Acceptance)

Apply rewrites probabilistically based on energy delta:

```rust
fn should_apply_rule(&self, rule: &Rewrite, node: &ENode) -> bool {
    let current_energy = self.cost_model.cost(node);
    let projected_energy = self.estimate_rewrite_energy(rule, node);

    if projected_energy < current_energy {
        return true;  // Always accept optimization
    }

    // Boltzmann probability for expansion
    let delta = projected_energy - current_energy;
    let prob = (-delta / self.temperature).exp();
    rand::random::<f64>() < prob
}
```

### 12.3 Bounded E-Graph (Annealing, NOT Quenching)

**Rejected**: Re-seeding (destroys equivalence lattice)
**Accepted**: Pruning (annealing - removes impurities, preserves structure)

```rust
fn prune_egraph(egraph: &mut EGraph, root: Id, keep_top_k: usize) {
    let reachable = compute_reachable(egraph, root);

    for class in egraph.classes_mut() {
        if class.nodes.len() > keep_top_k {
            class.nodes.sort_by_key(|n| cost(n));
            class.nodes.truncate(keep_top_k);
        }
    }

    egraph.retain(|id, _| reachable.contains(&id));
}
```

**Safety Valve**: If `egraph.total_size() > MEMORY_LIMIT` (1GB), force re-seed as panic dump. Compiler survival > code optimality.

### 12.4 SIMD SmoothE (No PyTorch)

For bootstrap compiler, use CPU SIMD instead of GPU:

```rust
// Use ndarray + AVX-512 for sparse matrix ops
// L2-cache-resident SIMD often faster than PCIe latency for <10k nodes
fn smoothe_cpu(egraph: &EGraph, root: Id) -> RecExpr<LoomLang> {
    // Softmax + gradient descent with explicit SIMD intrinsics
    // ...
}
```

// docs\LOOMLAB_ROADMAP.md
## Executive Summary

LoomLab is Loom's **exploratory discovery framework** combining **abduction**, **deduction**, and **induction** to discover novel algorithmic optimizations and tractable subclasses of hard problems. Unlike MAE (the production compiler's optimization mode), LoomLab is research-oriented: it searches for *new* patterns, not just applies known ones.

**Core Thesis**: Most NP-hard problems humans care about have hidden polynomial structure that hasn't been formally characterized. LoomLab automates the discovery of these structures.

**Design Principles**:
1. **Exploration First** - Unconstrained hypothesis generation; verification is separate
2. **Problem-Space Focus** - Explore the entire space of mathematical structures, not specific instances
3. **Meta-Algorithmic Iteration** - The strategies LoomLab uses to discover can themselves be improved
4. **Graduated Confidence** - From wild speculation → empirical testing → formal proof

**Shared Infrastructure**: LoomLab and MAE share the **Structural Representation Engine (SRE)** - see `docs/SRE_ARCHITECTURE.md`.

---

## Architecture Overview (v5 - Open-Ended Exploration)

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                         LoomLab v5 Architecture                              │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │                    EXPLORATION ENGINE                                │   │
│  │                                                                      │   │
│  │  Strategies (meta-algorithmic, tunable):                            │   │
│  │   • Relaxation walks - drop constraints systematically              │   │
│  │   • Combination search - pair structures (Christofides pattern)     │   │
│  │   • Random exploration - serendipitous cross-domain discovery       │   │
│  │   • Strengthening search - find tractable subclasses                │   │
│  │                                                                      │   │
│  │  Output: Raw hypotheses (many wrong, some brilliant)                │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                              │                                              │
│                              ▼                                              │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │              GRADUATED CONFIDENCE PIPELINE                           │   │
│  │                                                                      │   │
│  │  Tier 0: Wild speculation (just generated)                          │   │
│  │  Tier 1: Survives random testing                                    │   │
│  │  Tier 2: Passes SMT bounded model checking                          │   │
│  │  Tier 3: Has proof sketch / literature support                      │   │
│  │  Tier 4: Formally verified (optional: Cook's Translation / IMP(PV)) │   │
│  │                                                                      │   │
│  │  Key: Exploration continues regardless of verification tier         │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                              │                                              │
│                              ▼                                              │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │                    META-STRATEGY LEARNER                             │   │
│  │                                                                      │   │
│  │  Tracks: which strategies produce good hypotheses                   │   │
│  │  Tunes: strategy parameters based on discovery history              │   │
│  │  Goal: Improve HOW we discover, not just WHAT we discover           │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Phase 1: Foundation — COMPLETE (Spec)

### 1.1 SRE Structure Graph

**File**: `src/sre/graph.rs`

```rust
// Core types
pub enum Constraint {
    Hamiltonian, Connected, MinWeight, MaxWeight, TriangleInequality,
    DegreeExact(usize), DegreeAtLeast(usize), DegreeAtMost(usize),
    Acyclic, SubtourElimination, Integrality, Complete, Bipartite, Custom(String),
}

pub enum StructureRelationship {
    Relaxation { dropped_constraints: Vec<Constraint>, bound_type: BoundType, bound_quality: Option<f64> },
    Strengthening { added_constraints: Vec<Constraint> },
    Decomposition { component_role: String },
    Combination { combinator: CombinationType, result_name: String },
    Dual { theorem: String },
    Embedding,
}

pub struct SREGraph {
    graph: DiGraph<SRENode, StructureRelationship>,
    name_index: HashMap<String, NodeIndex>,
}

// Key methods
impl SREGraph {
    pub fn get_relaxations_by_name(&self, name: &str) -> Vec<(&str, &StructureRelationship)>;
    pub fn get_combinations_by_name(&self, name: &str) -> Vec<(&str, &StructureRelationship)>;
    pub fn neighbors(&self, name: &str) -> Vec<String>;
}
```

**Populated**: TSP, MetricTSP, MST, 1-Tree, Assignment, PerfectMatching, HamiltonianCycle, EulerianCircuit, Tree, MetricSpace, Permutation, Graph

### 1.2 Problem Decomposer

**File**: `src/loomlab/decomposer.rs`

```rust
pub struct BoundHypothesis {
    pub original_problem: String,
    pub relaxed_problem: String,
    pub bound_type: BoundType,
    pub dropped_constraints: Vec<Constraint>,
    pub statement: String,           // "Opt(MST) ≤ Opt(MetricTSP)"
    pub expected_quality: Option<f64>,
    pub explanation: String,
}

pub struct ProblemDecomposer {
    sre_graph: SREGraph,
}

impl ProblemDecomposer {
    pub fn generate_bound_hypotheses(&self, problem: &str) -> Vec<BoundHypothesis>;
    pub fn generate_transitive_hypotheses(&self, problem: &str, depth: usize) -> Vec<BoundHypothesis>;
    pub fn find_polynomial_bounds(&self, problem: &str) -> Vec<BoundHypothesis>;
}
```

### 1.3 CEGAR Integration

```rust
pub struct BoundChecker {
    decomposer: ProblemDecomposer,
    harness: TieredCEGARHarness,
}

impl BoundChecker {
    pub fn verify_hypothesis(&self, hypothesis: &BoundHypothesis) -> VerificationResult;
    pub fn quick_check(&self, hypothesis: &BoundHypothesis, max_size: usize, instances: usize) -> bool;
}

pub enum VerificationResult {
    Proven { tier1_max: usize, tier2_max: usize },
    Refuted { tier: usize, counter_example: String },
    Inconclusive { tier: usize, reason: String },
}
```

### 1.4 Test Coverage

| Suite | Tests | Status |
|-------|-------|--------|
| `test_sre_graph` | 9 | ✓ |
| `test_decomposer` | 7 | ✓ |
| `test_bound_checker` | 8 | ✓ |
| `test_constraint_algebra` | 24 | ✓ |

---

## Phase 2: Problem-Space Exploration ✓ COMPLETE (except 2.6)

### 2.1 Constraint Algebra ✓ COMPLETE

**Files**: `src/sre/constraint_algebra.rs`, `src/loomlab/decomposer.rs`

Problems as constraint sets with algebraic operations:

```rust
pub struct ConstraintSet {
    constraints: HashSet<Constraint>,
    objective: Objective,
}

impl ConstraintSet {
    pub fn relax(&self, constraint: &Constraint) -> (ConstraintSet, RelaxationResult);
    pub fn strengthen(&self, constraint: Constraint) -> ConstraintSet;
    pub fn enumerate_all_relaxations(&self, max_depth: usize) -> Vec<(Vec<Constraint>, ConstraintSet)>;
}

pub struct ProblemSignature { /* canonical representation */ }
pub struct ProblemRegistry { /* maps signatures to known problems */ }
```

**Key insight**: `relax(TSP, Hamiltonian) → SpanningTree` automatically generates bound hypothesis.

### 2.2 Multi-Constraint Relaxations ✓ COMPLETE

```rust
impl ConstraintSet {
    /// Generate all single-constraint relaxations
    pub fn single_relaxations(&self) -> Vec<RelaxationResult>;

    /// Generate all relaxations up to depth k (power set exploration)
    pub fn enumerate_all_relaxations(&self, max_depth: usize) -> Vec<(Vec<Constraint>, ConstraintSet)>;
}

/// Tracks implications: Connected + Acyclic → Tree
pub struct ConstraintImplications { ... }
```

### 2.3 Combination Discovery (Christofides Pattern) ✓ COMPLETE

**File**: `src/loomlab/decomposer.rs`

```rust
pub struct CombinationHypothesis {
    pub target_problem: String,
    pub component_a: String,
    pub component_b: String,
    pub combination_type: CombinationType,
    pub result_name: String,
    pub approximation_ratio: Option<f64>,
    pub statement: String,
    pub explanation: String,
}

pub struct CombinationPatternRegistry {
    patterns: Vec<CombinationPattern>,  // Known: Christofides, DoubleMST, 1-Tree, AssignmentBound
}

impl ProblemDecomposer {
    pub fn discover_combinations(&self, problem: &str) -> Vec<CombinationHypothesis>;
    pub fn discover_polynomial_algorithms(&self, problem: &str) -> Vec<CombinationHypothesis>;
}
```

**Discovered patterns**:
- MST + PerfectMatching → Christofides (1.5x for MetricTSP)
- MST + MST → DoubleMST (2.0x for MetricTSP)

### 2.4 Structure Space Navigation ✓ COMPLETE

**File**: `src/loomlab/decomposer.rs`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MathDomain {
    CombinatorialOptimization,
    GraphTheory,
    Algebra,
    MatroidTheory,
    MetricGeometry,
    Polyhedral,
    Other,
}

pub struct CrossDomainConnection {
    pub source: String,
    pub target: String,
    pub target_domain: MathDomain,
    pub connection_type: String,
    pub relevance: String,
}

pub struct StructureNavigator {
    cross_domain_links: Vec<(String, String, MathDomain, String)>,
    seed: u64,
}

pub struct ExplorationResult {
    pub path: Vec<String>,
    pub hypotheses: Vec<BoundHypothesis>,
    pub cross_domain: Vec<CrossDomainConnection>,
    pub visited: Vec<String>,
}

impl ProblemDecomposer {
    pub fn random_exploration(&self, start: &str, steps: usize) -> ExplorationResult;
    pub fn random_exploration_seeded(&self, start: &str, steps: usize, seed: u64) -> ExplorationResult;
    pub fn explore_cross_domain(&self, problem: &str) -> Vec<CrossDomainConnection>;
}
```

**Cross-domain links populated**:
- TSP → SymmetricGroup (Algebra) - "Tours are permutations"
- TSP → GraphicMatroid (MatroidTheory) - "Greedy optimal on matroids"
- MetricTSP → MetricSpace (MetricGeometry) - "Triangle inequality enables geometric algorithms"
- MetricTSP → TSPPolytope (Polyhedral) - "Subtour elimination LP"
- MST → GraphicMatroid (MatroidTheory) - "Greedy is optimal"
- Assignment → BipartiteGraph (GraphTheory) - "Perfect matching in bipartite"
- PerfectMatching → MatchingPolytope (Polyhedral)

### 2.5 Matroid Detection ✓ COMPLETE

**File**: `src/loomlab/matroid.rs`

```rust
pub struct MatroidDetector {
    config: MatroidDetectorConfig,
}

impl MatroidDetector {
    /// Test exchange property: If A, B independent, |A| > |B|, ∃a ∈ A-B: B ∪ {a} independent
    pub fn test_exchange_property(&mut self, oracle: &dyn IndependenceOracle) -> ExchangeTestResult;

    /// Test hereditary property: Subsets of independent sets are independent
    pub fn test_hereditary_property(&mut self, oracle: &dyn IndependenceOracle) -> HereditaryTestResult;

    /// Test rank function properties (submodularity, monotonicity, boundedness)
    pub fn test_rank_function(&mut self, oracle: &dyn IndependenceOracle) -> RankFunctionTestResult;

    /// Full matroid detection with characterization
    /// If matroid detected, greedy is optimal!
    pub fn detect_matroid_structure(&mut self, oracle: &dyn IndependenceOracle) -> Option<MatroidCharacterization>;
}

/// Independence oracle trait for testing matroid properties
pub trait IndependenceOracle: Send + Sync {
    fn is_independent(&self, set: &BTreeSet<usize>) -> bool;
    fn ground_set_size(&self) -> usize;
}

/// Built-in oracles
pub struct GraphicMatroidOracle;  // MST: acyclic edge sets
pub struct UniformMatroidOracle;  // U_{r,n}: all sets of size ≤ r
pub struct PartitionMatroidOracle; // Bounded elements per partition

/// Matroid types detected
pub enum MatroidType {
    Graphic, Cographic, Uniform, Partition, Transversal, Linear, Free, Unknown, NotMatroid
}
```

**Key Insight**: If `matroid_type.is_matroid() == true`, then **GREEDY IS OPTIMAL**.

**Integration with ProblemDecomposer**:
```rust
pub trait MatroidAnalysis {
    fn check_matroid_relaxation(&self, problem: &str) -> Option<MatroidCharacterization>;
    fn matroid_connections(&self, problem: &str) -> Vec<CrossDomainConnection>;
}
```

**Test Coverage**: `tests/test_loomlab_matroid.rs` - 18 tests

### 2.6 SMT Encoding Enhancement — PLANNED

Current `to_smt()` is a sketch. Need:
- [ ] Proper MST/TSP cost computation in SMT
- [ ] Tour/tree enumeration for small n
- [ ] Support for 1-Tree, Assignment bounds

---

## Phase 3: Meta-Algorithmic Iteration ✓ COMPLETE

**Key Insight**: LoomLab should improve HOW it discovers, not just WHAT it discovers.

**Files**: `src/loomlab/dreamcoder.rs`, `src/loomlab/monsters.rs`

### 3.1 Exploration Strategy Abstraction

```rust
pub trait ExplorationStrategy {
    fn name(&self) -> &str;
    fn generate_hypotheses(&self, decomposer: &ProblemDecomposer, problem: &str) -> Vec<Hypothesis>;
    fn parameters(&self) -> StrategyParameters;
    fn with_parameters(&self, params: StrategyParameters) -> Box<dyn ExplorationStrategy>;
}

pub struct StrategyParameters {
    pub depth: usize,
    pub breadth: usize,
    pub randomness: f64,
    pub domain_weights: HashMap<MathDomain, f64>,
    // ... extensible
}

// Concrete strategies
pub struct RelaxationWalkStrategy { ... }
pub struct CombinationSearchStrategy { ... }
pub struct RandomExplorationStrategy { ... }
pub struct CrossDomainJumpStrategy { ... }
```

### 3.2 Strategy Performance Tracking

```rust
pub struct StrategyPerformance {
    pub strategy_name: String,
    pub hypotheses_generated: usize,
    pub hypotheses_survived_tier1: usize,
    pub hypotheses_survived_tier2: usize,
    pub novel_discoveries: usize,  // Previously unknown patterns
    pub compute_time_ms: u64,
}

pub struct MetaStrategyLearner {
    history: Vec<(ExplorationStrategy, StrategyPerformance)>,

    /// Adjust strategy parameters based on past performance
    pub fn suggest_parameters(&self, strategy: &str) -> StrategyParameters;

    /// Rank strategies by discovery rate
    pub fn rank_strategies(&self) -> Vec<(String, f64)>;
}
```

### 3.3 Hypothesis Quality Scoring

```rust
pub struct HypothesisQuality {
    /// Current verification tier (0-4)
    pub confidence_tier: u8,

    /// Does it reduce to known pattern?
    pub reduces_to_literature: Option<String>,

    /// Structural novelty score
    pub novelty: f64,

    /// Estimated impact if true
    pub potential_impact: f64,
}
```

---

## Phase 4: Graduated Confidence Pipeline ✓ COMPLETE

### Architecture Overview

```
┌─────────────────────────────────────────────────────────────────────────────────┐
│                    GRADUATED CONFIDENCE PIPELINE                                 │
├─────────────────────────────────────────────────────────────────────────────────┤
│                                                                                 │
│  Tier 0: Wild Speculation                                                        │
│  ────────────────────────                                                        │
│  • Just generated from exploration engine                                        │
│  • Zero verification, maximum freedom                                            │
│  • Feeds into Tier 1 automatically                                               │
│                                                                                 │
│          │ (immediate, automatic)                                                │
│          ▼                                                                       │
│                                                                                 │
│  Tier 1: QuickCheck-Style Random Testing                                         │
│  ─────────────────────────────────────────                                       │
│  • Property-based random testing (n ≤ 12)                                        │
│  • Counterexample shrinking (minimal falsifiers)                                 │
│  • 1000+ random instances, ~1-5 seconds                                          │
│  • POPPER-style sequential falsification                                         │
│                                                                                 │
│          │ (automatic, fast)                                                     │
│          ▼                                                                       │
│                                                                                 │
│  Tier 2: SMT Bounded Model Checking                                              │
│  ──────────────────────────────────                                              │
│  • Exhaustive verification for small n (n ≤ 6-8)                                 │
│  • CEGAR loop for spurious counterexample elimination                            │
│  • Theory selection: LIA, BV, Arrays                                             │
│  • ~10-60 seconds per hypothesis                                                 │
│                                                                                 │
│          │ (automatic, moderate)                                                 │
│          ▼                                                                       │
│                                                                                 │
│  Tier 3: Proof Sketch + Literature Match                                         │
│  ───────────────────────────────────────                                         │
│  • DSP-style draft → sketch → prove pipeline                                     │
│  • Literature matching via embedding search                                      │
│  • Proof obligation generation (VCG)                                             │
│  • Semi-automated, human-in-loop optional                                        │
│                                                                                 │
│          │ (semi-automated)                                                      │
│          ▼                                                                       │
│                                                                                 │
│  Tier 4: Formal Verification (Optional)                                          │
│  ──────────────────────────────────────                                          │
│  • IMP(PV) / Cook's Translation / Lean4 export                                   │
│  • Full machine-checked proof                                                    │
│  • Required for MAE production export                                            │
│                                                                                 │
└─────────────────────────────────────────────────────────────────────────────────┘
```

### 4.1 Confidence Tiers (Expanded)

| Tier | Name | Method | Effort | Confidence |
|------|------|--------|--------|------------|
| 0 | Speculation | Generated, unverified | None | 0% |
| 1 | Empirical | QuickCheck + shrinking | ~1-5s | ~70% |
| 2 | BMC | SMT exhaustive (n≤8) | ~10-60s | ~95% |
| 3 | Sketch | Proof outline + literature | Minutes | ~99% |
| 4 | Verified | Machine-checked proof | Hours | 100% |

**Key Design Principle**: Exploration continues at ALL tiers. Verification is informational, not gatekeeping.

---

### 4.2 Tier 1: Active Property Testing (Jenkins Refinement)

**Research Basis**:
- [Coverage-Guided Fuzzing (AFL, libFuzzer)](https://www.fuzzingbook.org/html/GreyboxFuzzer.html)
- [S-TaLiRo/Breach Falsification](https://dl.acm.org/doi/10.1007/978-3-030-85248-1_15)
- [Bayesian Optimization](https://distill.pub/2020/bayesian-optimization/)
- [Uncertainty Sampling in Active Learning](https://lilianweng.github.io/posts/2022-02-20-active-learning/)
- [Maximum Entropy Experimental Design](https://rss.onlinelibrary.wiley.com/doi/pdf/10.1111/1467-9868.00225)

**Key Insight (Jenkins)**: Testing is an *information retrieval* problem. We want to find the counterexample that yields the **most bits of information** about the hypothesis. Random testing is lazy when we have structural knowledge.

**Core Principle**: "If we hypothesize that chromatic number is relevant, we shouldn't test random graphs—we should test *highly chromatic* graphs."

```
┌─────────────────────────────────────────────────────────────────────────────────┐
│              ACTIVE PROPERTY TESTING: THE THERMODYNAMIC TESTER                   │
├─────────────────────────────────────────────────────────────────────────────────┤
│                                                                                 │
│  Temperature HIGH (Exploration Phase)                                            │
│  ───────────────────────────────────                                             │
│  • Generate diverse, disparate instances                                         │
│  • Maximum entropy sampling: cover the space uniformly                           │
│  • Goal: Discover which regions of instance space matter                         │
│                                                                                 │
│                    │ (as information accumulates)                                │
│                    ▼                                                             │
│                                                                                 │
│  Temperature LOW (Exploitation Phase)                                            │
│  ──────────────────────────────────                                              │
│  • Focus on "hardest" instances found so far                                     │
│  • Robustness-guided search toward hypothesis boundary                           │
│  • Goal: Maximize P(H(I) = False) given observations                             │
│                                                                                 │
│  Feedback Loop: Failed hypotheses bias future generation distributions           │
│                                                                                 │
└─────────────────────────────────────────────────────────────────────────────────┘
```

```rust
/// File: src/loomlab/confidence/tier1_active.rs

pub struct ActivePropertyTester {
    /// Instance generator with adaptive bias
    generator: ActiveInstanceGenerator,

    /// Robustness monitor (S-TaLiRo style)
    robustness: RobustnessMonitor,

    /// Acquisition function for selecting next instance
    acquisition: AcquisitionFunction,

    /// Counterexample shrinker (retained from QuickCheck)
    shrinker: CounterexampleShrinker,

    /// Temperature schedule (simulated annealing)
    temperature: TemperatureSchedule,

    /// Configuration
    config: ActiveTestConfig,
}

pub struct ActiveTestConfig {
    /// Maximum problem size
    pub max_size: usize,           // Default: 12

    /// Total test budget
    pub test_budget: usize,        // Default: 1000

    /// Initial temperature (exploration)
    pub initial_temp: f64,         // Default: 1.0

    /// Final temperature (exploitation)
    pub final_temp: f64,           // Default: 0.01

    /// Cooling rate
    pub cooling_rate: f64,         // Default: 0.95

    /// Enable feedback-driven bias
    pub adaptive_bias: bool,       // Default: true
}

/// The core insight: Instances have "informativeness" scores
pub struct InstanceEntropy {
    /// How close is this instance to the hypothesis boundary?
    pub boundary_distance: f64,

    /// How different is this from previously tested instances?
    pub novelty: f64,

    /// Does this stress properties mentioned in the hypothesis?
    pub property_stress: f64,

    /// Combined information value
    pub information_value: f64,
}

pub struct ActiveTestResult {
    pub passed: bool,
    pub tests_run: usize,
    pub counterexample: Option<ShrunkCounterexample>,

    /// Information gained during testing
    pub information_bits: f64,

    /// Most informative instances found (even if passed)
    pub boundary_instances: Vec<BoundaryInstance>,

    /// Learned property biases for future testing
    pub learned_biases: PropertyBiases,
}
```

**The Active Instance Generator**:

```rust
/// Generator that learns what instances are informative
pub struct ActiveInstanceGenerator {
    /// Property distributions (learned from failures)
    property_distributions: HashMap<Property, Distribution>,

    /// Feature extractors for hypothesis-relevant properties
    feature_extractors: Vec<Box<dyn FeatureExtractor>>,

    /// History of tested instances and outcomes
    history: TestHistory,

    /// Current exploration/exploitation balance
    temperature: f64,
}

pub trait FeatureExtractor: Send + Sync {
    fn name(&self) -> &str;
    fn extract(&self, instance: &ProblemInstance) -> f64;
}

/// Built-in extractors for graph problems
pub struct ChromaticNumberExtractor;    // For coloring-related hypotheses
pub struct MaxCliqueExtractor;          // For clique-related hypotheses
pub struct TreeWidthEstimator;          // For structural complexity
pub struct PlanarityChecker;            // For planarity-related hypotheses
pub struct MetricViolationExtractor;    // For triangle inequality testing

impl ActiveInstanceGenerator {
    /// Generate next instance guided by information value
    pub fn generate(&mut self, hypothesis: &Hypothesis) -> ProblemInstance {
        // Extract properties mentioned in hypothesis
        let target_properties = hypothesis.extract_properties();

        if self.temperature > 0.5 {
            // HIGH TEMPERATURE: Maximize entropy (exploration)
            self.generate_diverse(&target_properties)
        } else {
            // LOW TEMPERATURE: Maximize falsification probability
            self.generate_adversarial(&target_properties)
        }
    }

    /// Generate diverse instance (exploration)
    fn generate_diverse(&self, props: &[Property]) -> ProblemInstance {
        // Maximum entropy: sample to fill coverage gaps
        let coverage_gaps = self.find_coverage_gaps();
        self.sample_from_gaps(coverage_gaps, props)
    }

    /// Generate adversarial instance (exploitation)
    fn generate_adversarial(&self, props: &[Property]) -> ProblemInstance {
        // Focus on boundary: instances that almost failed before
        let boundary = self.identify_boundary_region();

        // Mutate toward higher property stress
        let seed = self.select_boundary_seed();
        self.mutate_toward_boundary(seed, props)
    }

    /// The key feedback mechanism: bias toward failure-prone regions
    pub fn bias_towards(&mut self, property: &Property, weight: f64) {
        let dist = self.property_distributions
            .entry(property.clone())
            .or_insert(Distribution::uniform());

        // Shift distribution toward extreme values of this property
        dist.shift_toward_extreme(weight);
    }
}
```

**Acquisition Functions (Bayesian-inspired)**:

```rust
/// Decides which instance to test next
pub enum AcquisitionFunction {
    /// Expected Improvement: E[max(0, f(x) - f_best)]
    ExpectedImprovement,

    /// Upper Confidence Bound: μ(x) + κσ(x)
    UCB { kappa: f64 },

    /// Maximum Entropy: maximize H(Y|x)
    MaxEntropy,

    /// Probability of Falsification: P(H fails | x)
    ProbFalsification,

    /// Hybrid: balance exploration and exploitation
    Hybrid {
        exploration_weight: f64,  // Tied to temperature
    },
}

impl AcquisitionFunction {
    /// Score an instance for testing priority
    pub fn score(
        &self,
        instance: &ProblemInstance,
        surrogate: &SurrogateModel,
        hypothesis: &Hypothesis,
    ) -> f64 {
        match self {
            Self::ExpectedImprovement => {
                let (mu, sigma) = surrogate.predict(instance);
                let best = surrogate.best_observed();
                expected_improvement(mu, sigma, best)
            }
            Self::UCB { kappa } => {
                let (mu, sigma) = surrogate.predict(instance);
                mu + kappa * sigma
            }
            Self::MaxEntropy => {
                let (_, sigma) = surrogate.predict(instance);
                sigma  // High uncertainty = high entropy
            }
            Self::ProbFalsification => {
                // Estimate P(hypothesis fails on instance)
                surrogate.prob_failure(instance, hypothesis)
            }
            Self::Hybrid { exploration_weight } => {
                let exploit = self.prob_falsification(instance, surrogate, hypothesis);
                let explore = self.max_entropy(instance, surrogate);
                exploration_weight * explore + (1.0 - exploration_weight) * exploit
            }
        }
    }
}
```

**Robustness-Guided Search (S-TaLiRo style)**:

```rust
/// Robustness: How "close" is an instance to falsifying the hypothesis?
/// Negative robustness = falsification
pub struct RobustnessMonitor {
    /// Robustness computation for bound hypotheses
    bound_robustness: BoundRobustness,

    /// Robustness history for gradient estimation
    history: Vec<(ProblemInstance, f64)>,
}

impl RobustnessMonitor {
    /// Compute robustness: positive = passes, negative = fails
    /// Magnitude indicates "margin"
    pub fn compute_robustness(
        &self,
        hypothesis: &Hypothesis,
        instance: &ProblemInstance,
    ) -> f64 {
        match hypothesis {
            Hypothesis::Bound(bound) => {
                // "Opt(MST) ≤ Opt(TSP)"
                // Robustness = Opt(TSP) - Opt(MST)
                let relaxed_opt = solve_relaxed(instance, &bound.relaxed_problem);
                let original_opt = solve_original(instance, &bound.original_problem);
                original_opt - relaxed_opt  // Positive if bound holds
            }
            Hypothesis::Property(prop) => {
                // How "close" to violating the property?
                prop.robustness(instance)
            }
        }
    }

    /// Estimate gradient: which direction increases falsification probability?
    pub fn estimate_gradient(&self) -> MutationDirection {
        // Use finite differences on recent robustness values
        let recent = &self.history[self.history.len() - 10..];
        self.finite_difference_gradient(recent)
    }
}
```

**The Thermodynamic Tester (Main Loop)**:

```rust
impl ActivePropertyTester {
    pub fn test(&mut self, hypothesis: &Hypothesis) -> ActiveTestResult {
        let mut best_robustness = f64::INFINITY;
        let mut boundary_instances = vec![];
        let mut information_bits = 0.0;

        for iter in 0..self.config.test_budget {
            // Update temperature (simulated annealing schedule)
            self.temperature.update(iter);

            // Generate instance using current bias
            let instance = self.generator.generate(hypothesis);

            // Compute robustness (distance to failure)
            let robustness = self.robustness.compute_robustness(hypothesis, &instance);

            // Test passed/failed?
            if robustness < 0.0 {
                // FALSIFIED! Shrink to minimal counterexample
                let shrunk = self.shrinker.shrink(hypothesis, instance);
                return ActiveTestResult {
                    passed: false,
                    counterexample: Some(shrunk),
                    information_bits,
                    boundary_instances,
                    learned_biases: self.generator.export_biases(),
                    ..
                };
            }

            // Track boundary instances (near-misses)
            if robustness < best_robustness * 1.1 {
                boundary_instances.push(BoundaryInstance {
                    instance: instance.clone(),
                    robustness,
                });
                best_robustness = robustness.min(best_robustness);
            }

            // Update information estimate
            let entropy = self.compute_instance_entropy(&instance, robustness);
            information_bits += entropy.information_value;

            // FEEDBACK: Bias generator toward this region
            if robustness < self.config.boundary_threshold {
                let properties = hypothesis.extract_properties();
                for prop in properties {
                    let stress = self.generator.measure_property_stress(&instance, &prop);
                    self.generator.bias_towards(&prop, stress);
                }
            }
        }

        // Passed all tests
        ActiveTestResult {
            passed: true,
            tests_run: self.config.test_budget,
            counterexample: None,
            information_bits,
            boundary_instances,
            learned_biases: self.generator.export_biases(),
        }
    }
}
```

**Integration with DreamCoder (Meta-Learning)**:

```rust
/// The MetaStrategyLearner tunes test generators, not just search strategies
impl MetaStrategyLearner {
    /// Learn from test outcomes to improve future generation
    pub fn learn_from_testing(
        &mut self,
        hypothesis: &Hypothesis,
        result: &ActiveTestResult,
    ) {
        // What properties were stressed when we found counterexamples?
        if let Some(ce) = &result.counterexample {
            for prop in hypothesis.extract_properties() {
                let stress = measure_property_stress(ce, &prop);
                self.property_importance.update(&prop, stress);
            }
        }

        // What boundary instances almost failed?
        for boundary in &result.boundary_instances {
            self.near_miss_patterns.record(&boundary.instance);
        }

        // Update default biases for similar hypotheses
        let pattern = hypothesis.to_pattern();
        self.default_biases.insert(pattern, result.learned_biases.clone());
    }
}
```

**Counterexample Shrinking (Retained from QuickCheck)**:

```rust
pub struct CounterexampleShrinker {
    strategies: Vec<ShrinkStrategy>,
}

pub enum ShrinkStrategy {
    /// Remove elements one at a time
    DeleteElement,

    /// Reduce numeric values toward zero
    ReduceValue,

    /// Simplify graph structure (remove edges)
    SimplifyGraph,

    /// Contract similar vertices
    ContractVertices,

    /// Binary search on problem size
    BinarySearchSize,

    /// Gradient descent on robustness (NEW)
    RobustnessGradient,
}

impl CounterexampleShrinker {
    /// Shrink counterexample to minimal failing case
    pub fn shrink(
        &self,
        hypothesis: &Hypothesis,
        original: ProblemInstance,
    ) -> ShrunkCounterexample {
        let mut current = original.clone();
        let mut trace = vec![original];

        for _ in 0..self.max_iters {
            let candidates = self.generate_smaller(&current);

            // Find smallest that still fails
            if let Some(smaller) = candidates
                .into_iter()
                .filter(|c| !self.verify_hypothesis(hypothesis, c))
                .min_by_key(|c| c.size())
            {
                trace.push(smaller.clone());
                current = smaller;
            } else {
                break;
            }
        }

        ShrunkCounterexample {
            original: trace[0].clone(),
            shrunk: current,
            shrink_trace: trace,
            failure_reason: self.explain_failure(hypothesis, &current),
        }
    }
}
```

---

### 4.3 Tier 2: SMT Bounded Model Checking (with Tier 1 Integration)

**Research Basis**: CBMC, KLEE, CEGAR (Clarke et al.)

**Key Insight**: SMT solving provides exhaustive verification for small instances. The CEGAR loop handles spurious counterexamples.

**Integration with Tier 1 (Jenkins)**: BMC should be **seeded** by Tier 1's boundary instances and property biases. Don't search blindly—start from where the Thermodynamic Tester found near-misses.

```rust
/// File: src/loomlab/confidence/tier2_bmc.rs

pub struct BMCEngine {
    /// Z3 solver context
    solver: z3::Solver,

    /// CEGAR refinement state
    cegar_state: CEGARState,

    /// Configuration
    config: BMCConfig,

    /// NEW: Tier 1 information for guided search
    tier1_hints: Option<Tier1Hints>,
}

/// Information passed from Tier 1 to guide BMC
pub struct Tier1Hints {
    /// Boundary instances found (near-misses)
    pub boundary_instances: Vec<BoundaryInstance>,

    /// Learned property biases
    pub property_biases: PropertyBiases,

    /// Properties that were stressed in near-misses
    pub stressed_properties: Vec<(Property, f64)>,

    /// Information bits gained (confidence measure)
    pub information_bits: f64,
}

pub struct BMCConfig {
    /// Maximum problem size for exhaustive verification
    pub max_n: usize,              // Default: 8

    /// SMT timeout per query
    pub timeout_ms: u64,           // Default: 30000

    /// Theory selection
    pub theory: SMTTheory,         // Default: LIA

    /// Enable CEGAR refinement
    pub cegar: bool,               // Default: true

    /// Maximum CEGAR iterations
    pub max_cegar_iters: usize,    // Default: 10

    /// NEW: Use boundary instances to seed search
    pub use_tier1_seeding: bool,   // Default: true

    /// NEW: Add property constraints from Tier 1 biases
    pub use_property_constraints: bool, // Default: true
}

pub enum SMTTheory {
    /// Linear Integer Arithmetic - most general
    LIA,

    /// Bitvectors - fixed-width integers, faster
    BV { width: u32 },

    /// Arrays - for sequence problems
    Arrays,

    /// Uninterpreted Functions - for abstract properties
    UF,
}

pub struct BMCResult {
    pub verified: bool,
    pub max_n_checked: usize,
    pub counterexample: Option<ConcreteCounterexample>,
    pub cegar_iterations: usize,
    pub solve_time_ms: u64,

    /// NEW: Did boundary seeding help find counterexample faster?
    pub seeding_effective: bool,

    /// NEW: Which property constraints were most useful?
    pub useful_constraints: Vec<Property>,
}

impl BMCEngine {
    /// Bounded model check with Tier 1 seeding
    pub fn verify_with_hints(
        &mut self,
        hypothesis: &Hypothesis,
        tier1_result: &ActiveTestResult,
    ) -> BMCResult {
        // Extract hints from Tier 1
        self.tier1_hints = Some(Tier1Hints {
            boundary_instances: tier1_result.boundary_instances.clone(),
            property_biases: tier1_result.learned_biases.clone(),
            stressed_properties: self.extract_stressed_props(&tier1_result.boundary_instances),
            information_bits: tier1_result.information_bits,
        });

        // STRATEGY 1: First, check boundary instances from Tier 1
        // These are the "almost failed" cases - most likely to have counterexamples nearby
        if self.config.use_tier1_seeding {
            for boundary in &tier1_result.boundary_instances {
                // Encode: ∃instance "near" boundary: ¬hypothesis(instance)
                let seeded_formula = self.encode_seeded_search(hypothesis, &boundary.instance);

                if let SATResult::Sat(model) = self.solver.check(&seeded_formula) {
                    let ce = self.extract_counterexample(&model);
                    if self.verify_real_counterexample(hypothesis, &ce) {
                        return BMCResult {
                            verified: false,
                            counterexample: Some(ce),
                            seeding_effective: true,
                            ..Default::default()
                        };
                    }
                }
            }
        }

        // STRATEGY 2: Add property constraints from Tier 1 biases
        // Focus on regions where the property stress was high
        let property_constraints = if self.config.use_property_constraints {
            self.encode_property_constraints(&tier1_result.learned_biases)
        } else {
            vec![]
        };

        // STRATEGY 3: Standard exhaustive search (but with property constraints)
        for n in 1..=self.config.max_n {
            let mut formula = self.encode_negation(hypothesis, n);

            // Add property constraints to focus search
            for constraint in &property_constraints {
                formula = z3::and(&[formula, constraint.clone()]);
            }

            match self.solver.check(&formula) {
                SATResult::Sat(model) => {
                    let ce = self.extract_counterexample(&model);

                    if self.config.cegar {
                        match self.cegar_refine(hypothesis, ce) {
                            CEGARResult::RealCounterexample(ce) => {
                                return BMCResult {
                                    verified: false,
                                    counterexample: Some(ce),
                                    seeding_effective: false,
                                    useful_constraints: self.identify_useful_constraints(&ce),
                                    ..Default::default()
                                };
                            }
                            CEGARResult::Spurious => continue,
                            CEGARResult::MaxIterations => {
                                return BMCResult { verified: false, ..Default::default() };
                            }
                        }
                    } else {
                        return BMCResult { verified: false, counterexample: Some(ce), ..Default::default() };
                    }
                }
                SATResult::Unsat => continue,
                SATResult::Unknown => {
                    return BMCResult { verified: false, max_n_checked: n - 1, ..Default::default() };
                }
            }
        }

        BMCResult {
            verified: true,
            max_n_checked: self.config.max_n,
            seeding_effective: false,
            useful_constraints: property_constraints.iter().map(|c| c.property.clone()).collect(),
            ..Default::default()
        }
    }

    /// Encode search "near" a boundary instance
    fn encode_seeded_search(
        &self,
        hypothesis: &Hypothesis,
        seed: &ProblemInstance,
    ) -> z3::Formula {
        // Instance variables
        let instance = self.encode_instance_vars(seed.size());

        // Constraint: instance is "close" to seed (Hamming distance ≤ k)
        let near_seed = self.encode_neighborhood(seed, self.config.max_neighborhood_distance);

        // Constraint: hypothesis fails on instance
        let fails = self.encode_negation_at_instance(hypothesis, &instance);

        z3::and(&[near_seed, fails])
    }

    /// Encode property constraints from learned biases
    fn encode_property_constraints(&self, biases: &PropertyBiases) -> Vec<z3::Formula> {
        biases.iter()
            .filter(|(_, weight)| *weight > 0.5)  // Only high-weight properties
            .map(|(prop, weight)| {
                // Encode: property stress should be high
                self.encode_property_stress_constraint(prop, *weight)
            })
            .collect()
    }
}
```

**CEGAR Loop (Counterexample-Guided Abstraction Refinement)**:

```rust
/// CEGAR: Eliminate spurious counterexamples by refining abstraction
pub struct CEGARState {
    /// Current abstraction predicates
    predicates: Vec<AbstractPredicate>,

    /// Refinement history
    history: Vec<RefinementStep>,
}

pub enum CEGARResult {
    /// Counterexample is real - hypothesis is false
    RealCounterexample(ConcreteCounterexample),

    /// Counterexample was spurious - abstraction refined
    Spurious,

    /// Hit iteration limit
    MaxIterations,
}

impl BMCEngine {
    /// CEGAR refinement loop
    fn cegar_refine(
        &mut self,
        hypothesis: &Hypothesis,
        abstract_ce: AbstractCounterexample,
    ) -> CEGARResult {
        for iter in 0..self.config.max_cegar_iters {
            // Step 1: Concretize - try to find real instance matching abstract CE
            match self.concretize(&abstract_ce) {
                Some(concrete) => {
                    // Step 2: Verify - does hypothesis actually fail on this?
                    if !self.concrete_verify(hypothesis, &concrete) {
                        // Real counterexample!
                        return CEGARResult::RealCounterexample(concrete);
                    } else {
                        // Spurious - concrete doesn't actually fail
                        // Step 3: Refine - add predicate to eliminate this spurious CE
                        let new_predicate = self.extract_refinement_predicate(&abstract_ce, &concrete);
                        self.cegar_state.predicates.push(new_predicate);

                        // Re-encode with refined abstraction
                        self.refine_encoding();
                        return CEGARResult::Spurious;
                    }
                }
                None => {
                    // Can't concretize - spurious by construction
                    return CEGARResult::Spurious;
                }
            }
        }

        CEGARResult::MaxIterations
    }
}
```

**SMT Encoding for Common Hypothesis Types**:

```rust
impl BMCEngine {
    /// Encode "Opt(Relaxed) ≤ Opt(Original)" for size n
    fn encode_bound_hypothesis(&self, hyp: &BoundHypothesis, n: usize) -> z3::Formula {
        // Variables for graph/instance
        let instance = self.encode_instance_vars(n);

        // Constraint: instance is valid (connected, weights in range, etc.)
        let valid = self.encode_validity(&instance, n);

        // Objective values
        let opt_original = self.encode_optimal(&instance, &hyp.original_problem);
        let opt_relaxed = self.encode_optimal(&instance, &hyp.relaxed_problem);

        // Negation: ∃instance: opt_relaxed > opt_original (violates bound)
        z3::and(&[valid, z3::gt(&opt_relaxed, &opt_original)])
    }

    /// Encode optimal value for MST
    fn encode_mst_optimal(&self, instance: &InstanceVars, n: usize) -> z3::Expr {
        // Use theory of linear arithmetic for edge weights
        // Encode MST via flow constraints or tree selection
        // ...
    }

    /// Encode optimal value for TSP (expensive - exponential)
    fn encode_tsp_optimal(&self, instance: &InstanceVars, n: usize) -> z3::Expr {
        // For small n, enumerate all permutations
        // Use subtour elimination constraints
        // ...
    }
}
```

---

### 4.4 Tier 3: Proof Sketch + Literature Match (with Lower Tier Integration)

**Research Basis**: DSP (Draft, Sketch, Prove), LeanCopilot, POPPER

**Key Insight**: Bridge informal reasoning to formal proofs. Match against known results.

**Integration with Lower Tiers (Jenkins)**: Proof sketches should be **informed** by boundary instances and property biases from Tiers 1-2. If Tier 1 found that "chromatic number stress" correlates with near-failures, the proof sketch should address coloring-related invariants.

```rust
/// File: src/loomlab/confidence/tier3_sketch.rs

pub struct ProofSketchEngine {
    /// Literature database (embeddings for search)
    literature: LiteratureIndex,

    /// Proof obligation generator
    vcg: VCGenerator,

    /// Sketch templates for common patterns
    templates: Vec<ProofTemplate>,

    /// NEW: Lower tier evidence for sketch guidance
    lower_tier_evidence: Option<LowerTierEvidence>,
}

/// Evidence from Tiers 1-2 to guide proof sketch generation
pub struct LowerTierEvidence {
    /// Boundary instances from Tier 1 (where hypothesis almost failed)
    pub boundary_instances: Vec<BoundaryInstance>,

    /// Properties correlated with near-failures
    pub critical_properties: Vec<(Property, f64)>,

    /// Information bits gained (confidence measure)
    pub tier1_info_bits: f64,

    /// Did BMC seeding work? (suggests structure in counterexample space)
    pub bmc_seeding_effective: bool,

    /// Useful property constraints from BMC
    pub bmc_useful_constraints: Vec<Property>,
}

pub struct ProofSketch {
    /// Informal reasoning steps
    pub steps: Vec<ProofStep>,

    /// Generated proof obligations
    pub obligations: Vec<ProofObligation>,

    /// Literature matches
    pub literature_matches: Vec<LiteratureMatch>,

    /// Confidence assessment
    pub confidence: f64,

    /// NEW: Properties that need addressing (from lower tier evidence)
    pub critical_invariants: Vec<CriticalInvariant>,

    /// NEW: Suggested proof strategies based on lower tier patterns
    pub suggested_strategies: Vec<ProofStrategy>,
}

/// An invariant identified as critical by lower tier evidence
pub struct CriticalInvariant {
    pub property: Property,
    pub importance: f64,  // From Tier 1 property stress
    pub reason: String,   // "Near-failures correlated with high chromatic#"
}

/// Proof strategy suggested by lower tier patterns
pub enum ProofStrategy {
    /// Boundary instances suggest case analysis needed
    CaseAnalysis { cases: Vec<String> },

    /// Property correlations suggest induction on property
    InductionOn { property: Property },

    /// Literature match provides direct approach
    ApplyKnownTheorem { theorem: String, adaptation: String },

    /// Counterexample structure suggests contradiction approach
    Contradiction { structure: String },
}

pub struct ProofStep {
    pub claim: String,
    pub justification: Justification,
}

pub enum Justification {
    /// Direct from hypothesis definition
    Definition,

    /// From a previous step
    Deduction { from: Vec<usize> },

    /// Literature reference
    Citation { reference: String },

    /// Known theorem
    Theorem { name: String },

    /// Requires verification (proof obligation)
    ToVerify { obligation_id: usize },
}

impl ProofSketchEngine {
    /// Generate proof sketch with lower tier evidence
    pub fn sketch_with_evidence(
        &self,
        hypothesis: &Hypothesis,
        tier1_result: &ActiveTestResult,
        tier2_result: &BMCResult,
    ) -> ProofSketch {
        // Build lower tier evidence
        let evidence = LowerTierEvidence {
            boundary_instances: tier1_result.boundary_instances.clone(),
            critical_properties: self.extract_critical_props(&tier1_result.learned_biases),
            tier1_info_bits: tier1_result.information_bits,
            bmc_seeding_effective: tier2_result.seeding_effective,
            bmc_useful_constraints: tier2_result.useful_constraints.clone(),
        };
        self.lower_tier_evidence = Some(evidence);

        // Step 1: Match against known patterns
        let pattern = self.match_pattern(hypothesis);

        // Step 2: Instantiate template
        let raw_sketch = self.templates[pattern].instantiate(hypothesis);

        // Step 3: Generate proof obligations
        let obligations = self.vcg.generate_obligations(&raw_sketch);

        // Step 4: Search literature for supporting results
        // NEW: Augment query with critical properties from lower tiers
        let augmented_query = self.augment_query_with_evidence(hypothesis, &evidence);
        let matches = self.literature.search_similar(&augmented_query);

        // Step 5: Identify critical invariants from lower tier evidence
        let critical_invariants = self.identify_critical_invariants(&evidence);

        // Step 6: Suggest proof strategies based on patterns
        let suggested_strategies = self.suggest_strategies(&evidence, &matches);

        // Step 7: Assess confidence (adjusted by lower tier evidence)
        let confidence = self.assess_confidence_with_evidence(
            &raw_sketch, &obligations, &matches, &evidence
        );

        ProofSketch {
            steps: raw_sketch,
            obligations,
            literature_matches: matches,
            confidence,
            critical_invariants,
            suggested_strategies,
        }
    }

    /// Identify critical invariants from boundary instances and property biases
    fn identify_critical_invariants(&self, evidence: &LowerTierEvidence) -> Vec<CriticalInvariant> {
        evidence.critical_properties.iter()
            .filter(|(_, importance)| *importance > 0.3)
            .map(|(prop, importance)| CriticalInvariant {
                property: prop.clone(),
                importance: *importance,
                reason: format!(
                    "Tier 1 found {:.0}% of boundary instances had high {} stress",
                    importance * 100.0,
                    prop.name()
                ),
            })
            .collect()
    }

    /// Suggest proof strategies based on lower tier patterns
    fn suggest_strategies(
        &self,
        evidence: &LowerTierEvidence,
        matches: &[LiteratureMatch],
    ) -> Vec<ProofStrategy> {
        let mut strategies = vec![];

        // If boundary instances cluster by property, suggest case analysis
        if let Some(clusters) = self.cluster_by_property(&evidence.boundary_instances) {
            if clusters.len() > 1 {
                strategies.push(ProofStrategy::CaseAnalysis {
                    cases: clusters.iter().map(|c| c.description.clone()).collect(),
                });
            }
        }

        // If BMC seeding was effective, structure exists in counterexample space
        if evidence.bmc_seeding_effective {
            if let Some(prop) = evidence.critical_properties.first() {
                strategies.push(ProofStrategy::InductionOn {
                    property: prop.0.clone(),
                });
            }
        }

        // If strong literature match exists, suggest applying it
        if let Some(best_match) = matches.first() {
            if best_match.similarity > 0.8 {
                strategies.push(ProofStrategy::ApplyKnownTheorem {
                    theorem: best_match.result.name.clone(),
                    adaptation: self.suggest_adaptation(&best_match.result),
                });
            }
        }

        strategies
    }
}
```

**Proof Obligation Generation (VCG)**:

```rust
/// Verification Condition Generator
pub struct VCGenerator {
    /// Known axioms and lemmas
    axioms: Vec<Axiom>,
}

pub struct ProofObligation {
    pub id: usize,
    pub statement: String,
    pub context: Vec<String>,  // Assumptions
    pub goal: String,
    pub difficulty: ObligationDifficulty,
}

pub enum ObligationDifficulty {
    /// Follows directly from definitions
    Trivial,

    /// Requires simple arithmetic/algebra
    Easy,

    /// Requires known lemma
    Medium { suggested_lemma: String },

    /// Requires novel insight
    Hard,

    /// Possibly undecidable
    Unknown,
}

impl VCGenerator {
    /// Generate proof obligations from sketch
    pub fn generate_obligations(&self, sketch: &[ProofStep]) -> Vec<ProofObligation> {
        let mut obligations = vec![];

        for (i, step) in sketch.iter().enumerate() {
            if let Justification::ToVerify { .. } = &step.justification {
                // Generate obligation for this step
                let context = self.collect_context(sketch, i);
                let goal = step.claim.clone();
                let difficulty = self.assess_difficulty(&context, &goal);

                obligations.push(ProofObligation {
                    id: obligations.len(),
                    statement: format!("Prove: {} (given: {:?})", goal, context),
                    context,
                    goal,
                    difficulty,
                });
            }
        }

        obligations
    }
}
```

**Literature Matching**:

```rust
/// Literature index for matching known results
pub struct LiteratureIndex {
    /// Embedding vectors for known theorems
    embeddings: HashMap<String, Vec<f32>>,

    /// Full text of known results
    results: HashMap<String, KnownResult>,
}

pub struct KnownResult {
    pub name: String,
    pub statement: String,
    pub reference: String,
    pub category: ResultCategory,
}

pub enum ResultCategory {
    /// Lower bound result
    LowerBound,

    /// Approximation ratio
    Approximation,

    /// Polynomial time algorithm
    PolyTime,

    /// Hardness result
    Hardness,

    /// Structural theorem (e.g., matroid properties)
    Structural,
}

pub struct LiteratureMatch {
    pub result: KnownResult,
    pub similarity: f64,
    pub relevance: String,
}

impl LiteratureIndex {
    /// Search for results similar to hypothesis
    pub fn search_similar(&self, hypothesis: &Hypothesis) -> Vec<LiteratureMatch> {
        // Embed hypothesis statement
        let query_embedding = self.embed(&hypothesis.statement);

        // Find nearest neighbors
        let mut matches: Vec<_> = self.embeddings
            .iter()
            .map(|(name, emb)| {
                let similarity = cosine_similarity(&query_embedding, emb);
                (name, similarity)
            })
            .filter(|(_, sim)| *sim > 0.7)
            .collect();

        matches.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());

        matches.into_iter()
            .take(5)
            .map(|(name, similarity)| LiteratureMatch {
                result: self.results[name].clone(),
                similarity,
                relevance: self.explain_relevance(hypothesis, &self.results[name]),
            })
            .collect()
    }
}
```

---

### 4.5 Tier 4: Formal Verification (Optional)

**Research Basis**: IMP(PV), Cook's Translation, Lean4

```rust
/// File: src/loomlab/confidence/tier4_formal.rs

pub struct FormalVerifier {
    /// Target proof system
    target: ProofSystem,
}

pub enum ProofSystem {
    /// Cook's IMP(PV) - polynomial time by construction
    IMPPV,

    /// Lean4 export
    Lean4,

    /// Coq export
    Coq,

    /// Direct SAT (Cook's Translation)
    SAT,
}

pub struct FormalProof {
    pub system: ProofSystem,
    pub proof_text: String,
    pub verified: bool,
    pub verification_time_ms: u64,
}

impl FormalVerifier {
    /// Attempt formal verification
    pub fn verify(&self, hypothesis: &Hypothesis, sketch: &ProofSketch) -> FormalVerificationResult {
        match self.target {
            ProofSystem::IMPPV => self.verify_imp_pv(hypothesis, sketch),
            ProofSystem::Lean4 => self.verify_lean4(hypothesis, sketch),
            ProofSystem::SAT => self.verify_sat(hypothesis, sketch),
            _ => unimplemented!(),
        }
    }

    /// Cook's Translation: IMP(PV) → Extended Frege → SAT
    fn verify_imp_pv(&self, hypothesis: &Hypothesis, sketch: &ProofSketch) -> FormalVerificationResult {
        // 1. Translate hypothesis to IMP(PV) program
        let program = self.to_imp_pv(hypothesis)?;

        // 2. Apply Cook's Translation to get Frege proof
        let frege = cooks_translation(&program);

        // 3. Verify Frege proof (or convert to SAT)
        if self.verify_frege(&frege) {
            FormalVerificationResult::Verified { proof: frege }
        } else {
            FormalVerificationResult::Failed { reason: "Frege verification failed" }
        }
    }
}
```

---

### 4.6 Tier Promotion Protocol (with Information Flow)

**Jenkins Refinement**: Each tier passes learned information to the next. This creates a "funnel of evidence" where higher tiers leverage lower tier discoveries.

```rust
/// File: src/loomlab/confidence/pipeline.rs

pub struct GraduatedConfidencePipeline {
    /// Tier 1: Active Property Testing (Jenkins refinement)
    tier1: ActivePropertyTester,

    /// Tier 2: BMC engine (with Tier 1 seeding)
    tier2: BMCEngine,

    /// Tier 3: Proof sketch engine (with lower tier evidence)
    tier3: ProofSketchEngine,

    /// Tier 4: Formal verifier (optional)
    tier4: Option<FormalVerifier>,

    /// Barrier detector (informational)
    barrier_detector: BarrierDetector,

    /// Configuration
    config: PipelineConfig,
}

pub struct PipelineConfig {
    /// Stop at tier (don't try higher tiers)
    pub max_tier: u8,

    /// Auto-promote on success
    pub auto_promote: bool,

    /// Parallel verification
    pub parallel: bool,

    /// Enable information flow between tiers (Jenkins)
    pub enable_tier_flow: bool,  // Default: true
}

/// Accumulated evidence from previous tiers
pub struct TierAccumulator {
    /// Tier 1 result (if passed)
    pub tier1_result: Option<ActiveTestResult>,

    /// Tier 2 result (if passed)
    pub tier2_result: Option<BMCResult>,

    /// Tier 3 sketch (if generated)
    pub tier3_sketch: Option<ProofSketch>,
}

pub struct PromotionResult {
    pub hypothesis_id: HypothesisId,
    pub from_tier: u8,
    pub to_tier: u8,
    pub success: bool,
    pub evidence: PromotionEvidence,

    /// NEW: Accumulated evidence for downstream tiers
    pub accumulator: TierAccumulator,
}

pub enum PromotionEvidence {
    Tier1 { active_result: ActiveTestResult },
    Tier2 { bmc_result: BMCResult },
    Tier3 { sketch: ProofSketch },
    Tier4 { formal_proof: FormalProof },
}

impl GraduatedConfidencePipeline {
    /// Attempt to promote hypothesis to next tier WITH information flow
    ///
    /// Key insight (Jenkins): Each tier's output is the next tier's input.
    /// - Tier 1 produces boundary instances → seeds Tier 2 BMC
    /// - Tier 2 produces useful constraints → guides Tier 3 proof sketch
    pub fn try_promote_with_flow(
        &mut self,
        hypothesis: &Hypothesis,
        accumulator: &mut TierAccumulator,
    ) -> PromotionResult {
        let current_tier = hypothesis.confidence_tier;

        match current_tier {
            0 => {
                // Tier 0 → Tier 1: Active Property Testing
                let result = self.tier1.test(hypothesis);

                if result.passed {
                    // Store for downstream tiers
                    accumulator.tier1_result = Some(result.clone());

                    PromotionResult {
                        from_tier: 0,
                        to_tier: 1,
                        success: true,
                        evidence: PromotionEvidence::Tier1 { active_result: result },
                        accumulator: accumulator.clone(),
                        ..Default::default()
                    }
                } else {
                    PromotionResult::failed_with_counterexample(result.counterexample)
                }
            }
            1 => {
                // Tier 1 → Tier 2: BMC with Tier 1 seeding
                let result = if self.config.enable_tier_flow {
                    // USE TIER 1 INFORMATION (Jenkins)
                    match &accumulator.tier1_result {
                        Some(tier1) => self.tier2.verify_with_hints(hypothesis, tier1),
                        None => self.tier2.verify(hypothesis),  // Fallback
                    }
                } else {
                    self.tier2.verify(hypothesis)
                };

                if result.verified {
                    accumulator.tier2_result = Some(result.clone());

                    PromotionResult {
                        from_tier: 1,
                        to_tier: 2,
                        success: true,
                        evidence: PromotionEvidence::Tier2 { bmc_result: result },
                        accumulator: accumulator.clone(),
                        ..Default::default()
                    }
                } else {
                    PromotionResult::failed_with_counterexample(result.counterexample)
                }
            }
            2 => {
                // Tier 2 → Tier 3: Proof sketch with lower tier evidence
                let sketch = if self.config.enable_tier_flow {
                    // USE LOWER TIER INFORMATION (Jenkins)
                    match (&accumulator.tier1_result, &accumulator.tier2_result) {
                        (Some(tier1), Some(tier2)) => {
                            self.tier3.sketch_with_evidence(hypothesis, tier1, tier2)
                        }
                        _ => self.tier3.sketch(hypothesis),  // Fallback
                    }
                } else {
                    self.tier3.sketch(hypothesis)
                };

                let promoted = sketch.confidence > 0.9
                    && sketch.obligations.iter().all(|o| o.difficulty != ObligationDifficulty::Unknown);

                if promoted {
                    accumulator.tier3_sketch = Some(sketch.clone());

                    PromotionResult {
                        from_tier: 2,
                        to_tier: 3,
                        success: true,
                        evidence: PromotionEvidence::Tier3 { sketch },
                        accumulator: accumulator.clone(),
                        ..Default::default()
                    }
                } else {
                    PromotionResult::partial(2, 3, sketch)
                }
            }
            3 => {
                // Tier 3 → Tier 4: Formal verification
                if let Some(ref verifier) = self.tier4 {
                    let sketch = accumulator.tier3_sketch.as_ref()
                        .unwrap_or(&self.tier3.sketch(hypothesis));

                    match verifier.verify(hypothesis, sketch) {
                        FormalVerificationResult::Verified { proof } => {
                            PromotionResult::success(3, 4, PromotionEvidence::Tier4 { formal_proof: proof })
                        }
                        _ => PromotionResult::failed(3, 4)
                    }
                } else {
                    PromotionResult::not_available(4)
                }
            }
            _ => PromotionResult::at_max_tier(),
        }
    }

    /// Full pipeline run: promote through all possible tiers with information flow
    pub fn run_full_pipeline(
        &mut self,
        hypothesis: &Hypothesis,
    ) -> FullPipelineResult {
        let mut accumulator = TierAccumulator::default();
        let mut current = hypothesis.clone();
        let mut promotions = vec![];

        while current.confidence_tier < self.config.max_tier {
            let result = self.try_promote_with_flow(&current, &mut accumulator);
            promotions.push(result.clone());

            if result.success {
                current.confidence_tier = result.to_tier;
            } else {
                break;
            }
        }

        // Detect barriers (informational, doesn't stop exploration)
        let barrier = self.barrier_detector.detect_barrier(&current);

        FullPipelineResult {
            final_tier: current.confidence_tier,
            promotions,
            accumulator,
            barrier,
            information_bits: accumulator.tier1_result
                .as_ref()
                .map(|r| r.information_bits)
                .unwrap_or(0.0),
        }
    }

    /// Get all hypotheses at or above given tier
    pub fn hypotheses_at_tier(&self, ledger: &ConjectureLedger, min_tier: u8) -> Vec<&Hypothesis> {
        ledger.all_hypotheses()
            .filter(|h| h.confidence_tier >= min_tier)
            .collect()
    }

    /// Batch promote all hypotheses that can be promoted
    pub fn promote_all(&mut self, ledger: &mut ConjectureLedger) -> Vec<FullPipelineResult> {
        let candidates: Vec<_> = ledger.hypotheses_at_tier(0).cloned().collect();

        candidates.into_iter()
            .map(|h| self.run_full_pipeline(&h))
            .collect()
    }
}

pub struct FullPipelineResult {
    pub final_tier: u8,
    pub promotions: Vec<PromotionResult>,
    pub accumulator: TierAccumulator,
    pub barrier: Option<DiscoveryBarrier>,
    pub information_bits: f64,
}
```

---

### 4.7 Barrier Detection (Informational, Not Blocking)

```rust
/// File: src/loomlab/confidence/barriers.rs

pub enum DiscoveryBarrier {
    /// Hypothesis reduces to weak pigeonhole principle
    /// (Interesting information about problem structure!)
    PigeonholeEquivalent {
        explanation: String,
        reference: String,  // CLO24
    },

    /// Requires counting argument beyond polynomial verification
    CountingArgument {
        explanation: String,
        lower_bound_type: String,
    },

    /// Known open problem
    OpenProblem {
        name: String,
        reference: String,
    },

    /// Hits algebrization barrier (Aaronson-Wigderson)
    AlgebrizationBarrier {
        explanation: String,
    },

    /// Requires non-relativizing technique
    NonRelativizing {
        explanation: String,
    },
}

pub struct BarrierDetector {
    /// Known barrier patterns
    patterns: Vec<BarrierPattern>,

    /// CLO24 reductions
    clo24_reductions: Vec<PigeonholeReduction>,
}

impl BarrierDetector {
    /// Detect if hypothesis hits known barrier
    /// Returns informational result, does NOT stop exploration
    pub fn detect_barrier(&self, hypothesis: &Hypothesis) -> Option<DiscoveryBarrier> {
        // Check CLO24 pigeonhole reductions
        if let Some(reduction) = self.check_pigeonhole_reduction(hypothesis) {
            return Some(DiscoveryBarrier::PigeonholeEquivalent {
                explanation: format!(
                    "This hypothesis is equivalent to proving {}. \
                     Chen-Li-Oliveira (2024) showed this reduces to weak pigeonhole, \
                     which is unprovable in bounded arithmetic.",
                    reduction.equivalent_statement
                ),
                reference: "CLO24".to_string(),
            });
        }

        // Check counting argument requirement
        if self.requires_counting_argument(hypothesis) {
            return Some(DiscoveryBarrier::CountingArgument {
                explanation: "This lower bound requires a counting argument \
                             that cannot be formalized in PV₁".to_string(),
                lower_bound_type: hypothesis.infer_bound_type(),
            });
        }

        // Check open problems
        if let Some(open) = self.matches_open_problem(hypothesis) {
            return Some(DiscoveryBarrier::OpenProblem {
                name: open.name,
                reference: open.reference,
            });
        }

        None
    }
}
```

**Key principle**: Hitting a barrier is *interesting data*, not a failure. Exploration continues.

---

### 4.8 Integration with Ledger and DreamCoder (with Information Flow)

```rust
/// Integration: Pipeline feeds results to Ledger and DreamCoder
/// Key insight (Jenkins): DreamCoder should learn not just from final outcomes,
/// but from the INFORMATION accumulated at each tier.
impl GraduatedConfidencePipeline {
    /// Process hypothesis through pipeline with full information flow
    pub fn process_and_record(
        &mut self,
        hypothesis: Hypothesis,
        ledger: &mut ConjectureLedger,
        dreamcoder: &mut DreamCoderCycle,
    ) -> ProcessResult {
        // Record trace start
        let trace_start = dreamcoder.start_trace(&hypothesis);

        // Run full pipeline with information flow
        let result = self.run_full_pipeline(&hypothesis);

        // Update ledger with final tier
        let mut current = hypothesis.clone();
        current.confidence_tier = result.final_tier;
        ledger.update_tier(&current);

        // Record barrier if detected
        if let Some(ref barrier) = result.barrier {
            ledger.record_barrier(&current, barrier);
        }

        // Feed DreamCoder with accumulated evidence (Jenkins refinement)
        self.feed_dreamcoder_evidence(dreamcoder, &hypothesis, &result);

        // Record trace end with full accumulator
        dreamcoder.end_trace_with_evidence(trace_start, &result);

        ProcessResult {
            final_tier: result.final_tier,
            promotions: result.promotions,
            barrier: result.barrier,
            accumulator: result.accumulator,
            information_bits: result.information_bits,
        }
    }

    /// Feed DreamCoder with evidence from each tier (Jenkins)
    ///
    /// Key insight: DreamCoder learns WHAT instances are informative,
    /// not just which hypotheses pass/fail. This creates a feedback loop
    /// where the Thermodynamic Tester gets smarter over time.
    fn feed_dreamcoder_evidence(
        &self,
        dreamcoder: &mut DreamCoderCycle,
        hypothesis: &Hypothesis,
        result: &FullPipelineResult,
    ) {
        // Learn from Tier 1 boundary instances
        if let Some(ref tier1) = result.accumulator.tier1_result {
            // What properties correlated with near-failures?
            for (prop, stress) in &tier1.learned_biases.property_stress {
                dreamcoder.record_property_stress(hypothesis, prop, *stress);
            }

            // Record boundary instances as "informative examples"
            for boundary in &tier1.boundary_instances {
                dreamcoder.record_informative_instance(&boundary.instance, boundary.robustness);
            }

            // Record total information gained
            dreamcoder.record_information_gain(hypothesis, tier1.information_bits);
        }

        // Learn from Tier 2 BMC patterns
        if let Some(ref tier2) = result.accumulator.tier2_result {
            // Did boundary seeding help? If so, there's structure to exploit
            if tier2.seeding_effective {
                dreamcoder.record_pattern(
                    "boundary_seeding_effective",
                    hypothesis.pattern_signature(),
                );
            }

            // Which properties constrained the search space effectively?
            for prop in &tier2.useful_constraints {
                dreamcoder.record_useful_constraint(prop);
            }
        }

        // Learn from Tier 3 proof sketch patterns
        if let Some(ref tier3) = result.accumulator.tier3_sketch {
            // What proof strategies worked?
            for strategy in &tier3.suggested_strategies {
                match strategy {
                    ProofStrategy::CaseAnalysis { cases } => {
                        dreamcoder.record_strategy("case_analysis", cases.len());
                    }
                    ProofStrategy::InductionOn { property } => {
                        dreamcoder.record_strategy("induction", property.name());
                    }
                    ProofStrategy::ApplyKnownTheorem { theorem, .. } => {
                        dreamcoder.record_strategy("known_theorem", theorem);
                    }
                    _ => {}
                }
            }

            // What critical invariants were identified?
            for inv in &tier3.critical_invariants {
                dreamcoder.record_critical_invariant(&inv.property, inv.importance);
            }
        }

        // Record failure patterns for learning
        for promo in &result.promotions {
            if !promo.success {
                dreamcoder.record_failure_at_tier(
                    hypothesis,
                    promo.from_tier,
                    &promo.evidence,
                );
            }
        }
    }
}

pub struct ProcessResult {
    pub final_tier: u8,
    pub promotions: Vec<PromotionResult>,
    pub barrier: Option<DiscoveryBarrier>,
    pub accumulator: TierAccumulator,
    pub information_bits: f64,
}
```

**Information Flow Diagram (Jenkins Architecture)**:

```
┌─────────────────────────────────────────────────────────────────────────────────┐
│                    INFORMATION FLOW BETWEEN TIERS                                │
├─────────────────────────────────────────────────────────────────────────────────┤
│                                                                                 │
│  Tier 0                                                                         │
│  ──────                                                                         │
│  • Hypothesis generated                                                          │
│          │                                                                       │
│          ▼                                                                       │
│  Tier 1: Active Property Testing                                                 │
│  ───────────────────────────────                                                 │
│  • INPUT: Hypothesis                                                             │
│  • OUTPUT: ActiveTestResult containing:                                          │
│    - boundary_instances: Vec<BoundaryInstance>    ─────────────────────┐        │
│    - learned_biases: PropertyBiases                                     │        │
│    - information_bits: f64                                              │        │
│          │                                                              │        │
│          ▼                                                              │        │
│  Tier 2: BMC Engine                                                     │        │
│  ───────────────────                                                    │        │
│  • INPUT: Hypothesis + Tier1Hints ◄─────────────────────────────────────┘        │
│    - boundary_instances → seeds neighborhood search                              │
│    - property_biases → adds SMT constraints                                      │
│  • OUTPUT: BMCResult containing:                                                 │
│    - seeding_effective: bool                      ─────────────────────┐        │
│    - useful_constraints: Vec<Property>                                 │        │
│          │                                                              │        │
│          ▼                                                              │        │
│  Tier 3: Proof Sketch                                                   │        │
│  ────────────────────                                                   │        │
│  • INPUT: Hypothesis + LowerTierEvidence ◄─────────────────────────────┘        │
│    - critical_properties → identifies invariants                                 │
│    - bmc_seeding_effective → suggests induction strategy                         │
│  • OUTPUT: ProofSketch containing:                                               │
│    - critical_invariants: Vec<CriticalInvariant>                                 │
│    - suggested_strategies: Vec<ProofStrategy>                                    │
│          │                                                                       │
│          ▼                                                                       │
│  DreamCoder Meta-Learning                                                        │
│  ─────────────────────────                                                       │
│  • LEARNS FROM: All tier outputs                                                 │
│    - property_stress → biases future Tier 1 generation                           │
│    - informative_instances → improves acquisition function                       │
│    - proof_strategies → guides future Tier 3 templates                           │
│                                                                                 │
└─────────────────────────────────────────────────────────────────────────────────┘
```

---

### 4.9 Implementation Plan

**Phase 4 consists of three sub-phases**:

```
┌─────────────────────────────────────────────────────────────────────────┐
│                    PHASE 4 IMPLEMENTATION PLAN                           │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                         │
│  Phase 4.1: Tier 1 - Active Property Testing (Jenkins)                   │
│  ─────────────────────────────────────────────────────                   │
│  • ActiveInstanceGenerator with adaptive bias                            │
│  • Acquisition functions (ExpectedImprovement, UCB, MaxEntropy)          │
│  • RobustnessMonitor (S-TaLiRo style distance-to-failure)               │
│  • Thermodynamic temperature schedule (exploration → exploitation)       │
│  • Feature extractors (chromatic#, clique, treewidth, planarity)        │
│  • Counterexample shrinking (retained from QuickCheck)                   │
│  File: src/loomlab/confidence/tier1_active.rs                            │
│                                                                         │
│  Phase 4.2: Tier 2 - BMC Engine                                          │
│  ──────────────────────────────                                          │
│  • SMT encoding for bound hypotheses                                     │
│  • CEGAR loop for spurious elimination                                   │
│  • Theory selection (LIA, BV, Arrays)                                    │
│  • Integration with existing Z3 infrastructure                           │
│  File: src/loomlab/confidence/tier2_bmc.rs                               │
│                                                                         │
│  Phase 4.3: Tier 3 + Pipeline Integration                                │
│  ────────────────────────────────────────                                │
│  • Proof sketch generation (templates)                                   │
│  • Literature matching (embedding search)                                │
│  • Proof obligation generation (VCG)                                     │
│  • Pipeline orchestration and ledger integration                         │
│  Files: src/loomlab/confidence/tier3_sketch.rs                           │
│         src/loomlab/confidence/pipeline.rs                               │
│         src/loomlab/confidence/barriers.rs                               │
│                                                                         │
│  Phase 4.4 (Optional): Tier 4 - Formal Verification                      │
│  ──────────────────────────────────────────────────                      │
│  • IMP(PV) translation                                                   │
│  • Lean4 export                                                          │
│  • Cook's Translation to SAT                                             │
│  File: src/loomlab/confidence/tier4_formal.rs                            │
│                                                                         │
└─────────────────────────────────────────────────────────────────────────┘
```

**Test Coverage Plan**:

| Suite | Tests | Description |
|-------|-------|-------------|
| `test_tier1_active.rs` | 18+ | ActiveGenerator, acquisition funcs, robustness, shrinking |
| `test_tier2_bmc.rs` | 12+ | SMT encoding, CEGAR, theory selection |
| `test_tier3_sketch.rs` | 10+ | Templates, VCG, literature matching |
| `test_pipeline_integration.rs` | 15+ | End-to-end promotion, ledger integration |
| `test_barriers.rs` | 8+ | CLO24 patterns, open problems |

**Dependencies**:
- Z3 solver (existing integration in `src/loomlab/solver.rs`)
- Proptest crate (Rust QuickCheck)
- serde (for literature index serialization)

---

### 4.10 Research References for Phase 4

| # | Reference | Relevance |
|---|-----------|-----------|
| 1 | [Coverage-Guided Fuzzing (AFL, libFuzzer)](https://www.fuzzingbook.org/html/GreyboxFuzzer.html) | Coverage feedback, mutation strategies |
| 2 | [S-TaLiRo/PSY-TaLiRo](https://dl.acm.org/doi/10.1007/978-3-030-85248-1_15) | Robustness-guided falsification for CPS |
| 3 | [Bayesian Optimization](https://distill.pub/2020/bayesian-optimization/) | Acquisition functions (EI, UCB) |
| 4 | [Active Learning Uncertainty Sampling](https://lilianweng.github.io/posts/2022-02-20-active-learning/) | Epistemic vs aleatoric uncertainty |
| 5 | [Maximum Entropy Experimental Design](https://rss.onlinelibrary.wiley.com/doi/pdf/10.1111/1467-9868.00225) | Information-theoretic sampling |
| 6 | [Simulated Annealing for Testing](https://dl.acm.org/doi/10.1007/s10836-013-5357-0) | Temperature schedules |
| 7 | CEGAR (Clarke et al., 2000) | Counterexample-guided abstraction refinement |
| 8 | CBMC | Bounded model checking |
| 9 | POPPER (Cropper & Morel, 2021) | Sequential falsification |
| 10 | DSP (Draft, Sketch, Prove) | Informal → formal bridging |
| 11 | I4 (Incremental Inference) | Progressive verification |
| 12 | LeanCopilot | Proof search guidance |
| 13 | CLO24 (Chen-Li-Oliveira, 2024) | Barrier detection (pigeonhole) |
| 14 | Cook's Translation | IMP(PV) → SAT |

---

## Phase 5: Domain Explorers — IN PROGRESS (with Pause/Resume Strategy)

### Phase 5 Execution Plan

```
┌─────────────────────────────────────────────────────────────────────────┐
│                    PHASE 5 PAUSE/RESUME STRATEGY                        │
├─────────────────────────────────────────────────────────────────────────┤
│                                                                         │
│  Phase 5.1: Algebraic Explorer (FULL)  ✓ COMPLETE                      │
│  ─────────────────────────────────────                                  │
│  • Group detection (S_n for TSP)                                        │
│  • Semiring detection (tropical for shortest paths)                     │
│  • Jenkins: Closed semirings for Kleene star                           │
│  • Jenkins: Signature Matcher for structure detection                   │
│  • Jenkins: Monoid-Tree synthesis for MapReduce                        │
│                                                                         │
│  Phase 5.2a: Data Structure Explorer (START) ✓ COMPLETE                 │
│  ────────────────────────────────────────────────────                   │
│  • Lower bounds library (Ω(n log n) sorting, etc.)                      │
│  • Hash table / tree trade-off detection                                │
│  • Data structure suggestion based on operation mix                     │
│                                                                         │
│  ═══════════════════════════════════════════════════════════════════    │
│  ★ Phase 4 (Graduated Confidence) ★ ✓ COMPLETE                          │
│  ═══════════════════════════════════════════════════════════════════    │
│                                                                         │
│  Implemented: src/loomlab/confidence/                                   │
│  • tier1_active.rs - Thermodynamic Tester with acquisition functions    │
│  • tier2_bmc.rs - BMC Engine with CEGAR and Tier 1 seeding             │
│  • tier3_sketch.rs - Proof sketch generation with literature match     │
│  • pipeline.rs - TierAccumulator, information flow between tiers       │
│  • barriers.rs - CLO24 barrier detection                                │
│  • DreamCoderCycle persistence (save/load)                              │
│                                                                         │
│  Phase 5.2b: Complete DS Explorer ✓ COMPLETE                            │
│  ──────────────────────────────────────────                             │
│  • Amortization detection ✓                                             │
│  • Persistence patterns ✓                                               │
│                                                                         │
│  Phase 5.3: Cross-Domain Vocabulary ✓ COMPLETE                          │
│  ────────────────────────────────────────────                           │
│  • Shared functor vocabulary between domains ✓                          │
│  • Automatic cross-domain hypothesis generation ✓                       │
│                                                                         │
└─────────────────────────────────────────────────────────────────────────┘
```

### 5.1 Algebraic Explorer ✓ COMPLETE

**File**: `src/loomlab/algebraic.rs`

```rust
/// Core algebraic structures with algorithmic implications
pub enum AlgebraicStructure {
    Group(GroupStructure),     // Symmetry reduction → quotient space
    Semiring(SemiringStructure), // DP algorithm selection
    Ring(RingStructure),       // Strassen-like divide & conquer
    Monoid(MonoidStructure),   // MapReduce parallelization
    Module(ModuleStructure),   // Pseudo-polynomial algorithms
    Lattice(LatticeStructure), // Fixed-point iteration
}

/// Semiring types determine optimal algorithm
pub enum SemiringType {
    Tropical,    // (min, +) → Dijkstra, Bellman-Ford
    MaxPlus,     // (max, +) → Critical path, longest path
    Boolean,     // Transitive closure, reachability
    Probability, // HMMs, forward-backward
    Viterbi,     // Best path decoding
    // ... more
}

/// Jenkins: Closed semiring has Kleene star a* = 1 ⊕ a ⊕ a² ⊕ ...
/// Enables path regular expressions and Floyd-Warshall
pub struct SemiringProperties {
    pub closed: bool,         // Has Kleene star
    pub idempotent: bool,     // a ⊕ a = a
    pub commutative: bool,    // a ⊗ b = b ⊗ a
    pub k_closed: Option<usize>, // Finite convergence
}

/// Jenkins: Signature Matcher detects structures from function shapes
pub struct SignatureMatcher {
    patterns: Vec<SignaturePattern>,
}

impl SignatureMatcher {
    /// Match function signatures to potential algebraic structures
    /// e.g., (T, T) → T + () → T looks like a Monoid
    pub fn match_signatures(&self, signatures: &[FunctionSignature]) -> Vec<PotentialStructure>;
}

/// Main explorer
pub struct AlgebraicExplorer {
    problem_structures: HashMap<String, Vec<AlgebraicStructure>>,
    signature_matcher: SignatureMatcher,
}

impl AlgebraicExplorer {
    pub fn detect_semiring(&self, problem: &str) -> Option<&SemiringStructure>;
    pub fn detect_group(&self, problem: &str) -> Option<&GroupStructure>;
    pub fn detect_monoid(&self, problem: &str) -> Option<&MonoidStructure>;
    pub fn detect_symmetry(&self, problem: &str) -> Option<SymmetryInfo>;

    /// Jenkins: Check if closed semiring enables Kleene star
    pub fn has_closed_semiring(&self, problem: &str) -> bool;

    /// Jenkins: Monoid + Tree = MapReduce pattern
    pub fn check_mapreduce_pattern(
        &self, has_tree: bool, monoid: Option<&MonoidStructure>
    ) -> Option<MapReducePattern>;

    pub fn generate_hypotheses(&self, problem: &str) -> Vec<AlgebraicHypothesis>;
    pub fn detect_from_signatures(&self, signatures: &[FunctionSignature]) -> Vec<PotentialStructure>;
}
```

**Key Insights Implemented**:
1. **Tropical semiring** (min, +) → Bellman-Ford, Dijkstra optimal
2. **Group structure** S_n → Symmetry breaking on quotient space
3. **Closed semiring** → Kleene star enables path regular expressions
4. **Monoid + Tree** → MapReduce parallelization

**Known Problem → Structure Mappings**:
| Problem | Structure | Implication |
|---------|-----------|-------------|
| ShortestPath | Tropical Semiring | Dijkstra, Bellman-Ford |
| APSP | Closed Tropical | Floyd-Warshall (Kleene star) |
| TransitiveClosure | Boolean Semiring | Warshall's algorithm |
| TSP | Symmetric Group S_n | Symmetry reduction |
| ViterbiDecoding | Viterbi Semiring | Viterbi algorithm |
| ParallelSum | Additive Monoid | MapReduce |

**Test Coverage**: `tests/test_loomlab_algebraic.rs` - 20+ tests

### 5.2a Data Structure Explorer (Basic) ✓ COMPLETE

**File**: `src/loomlab/datastructure.rs`

```rust
/// Library of known algorithmic lower bounds
pub struct LowerBoundLibrary {
    bounds: HashMap<String, Vec<LowerBound>>,
}

pub struct LowerBound {
    pub problem: String,           // "ComparisonSort"
    pub bound: String,             // "Ω(n log n)"
    pub complexity: Complexity,    // Linearithmic
    pub model: ComputationModel,   // ComparisonBased
    pub proof_technique: ProofTechnique,
    pub explanation: String,
}

/// Asymptotic complexity for comparison
pub enum Complexity {
    Constant, Logarithmic, Linear, Linearithmic, Quadratic, Cubic, Exponential, Unknown
}

/// Computation model under which bound holds
pub enum ComputationModel {
    ComparisonBased, AlgebraicDecisionTree, CellProbe, RAM, TuringMachine,
    InformationTheoretic, Communication, General
}

/// Data structure operation mix for selection
pub struct OperationMix {
    pub frequencies: HashMap<DSOperation, f64>,
}

impl OperationMix {
    pub fn is_read_heavy(&self) -> bool;
    pub fn is_write_heavy(&self) -> bool;
    pub fn needs_ordering(&self) -> bool;  // predecessor/successor/range
}

/// Data Structure Explorer
pub struct DataStructureExplorer {
    lower_bounds: LowerBoundLibrary,
    profiles: Vec<DataStructureProfile>,
}

impl DataStructureExplorer {
    /// Check if proposed complexity beats known lower bounds
    pub fn check_lower_bound(&self, problem: &str, proposed: Complexity, model: ComputationModel)
        -> BoundCheckResult;

    /// Suggest data structures for given operation mix
    pub fn suggest_structures(&self, mix: &OperationMix) -> Vec<DSSuggestion>;

    /// Analyze hash table vs BST trade-off
    pub fn hash_vs_tree_analysis(&self, mix: &OperationMix) -> HashVsTreeAnalysis;
}
```

**Known Lower Bounds**:
| Problem | Bound | Model | Proof |
|---------|-------|-------|-------|
| ComparisonSort | Ω(n log n) | Comparison | Information-theoretic |
| FindMinimum | Ω(n) | Comparison | Adversary |
| MedianFinding | Ω(n) | Comparison | Adversary |
| SortedArraySearch | Ω(log n) | Comparison | Decision tree |
| ElementDistinctness | Ω(n log n) | Algebraic | Ben-Or's theorem |
| ConvexHull | Ω(n log n) | Algebraic | Reduction from sorting |
| 3SUM | Ω(n²) conj. | General | Hardness conjecture |

**Data Structure Profiles**: Hash Table, Balanced BST, Binary Heap, Sorted Array, Union-Find

**Test Coverage**: Inline module tests (7 tests)

### 5.2b Data Structure Explorer (Complete) — PLANNED (after Phase 4)

### 5.3 Cross-Domain Vocabulary ✓ COMPLETE

**File**: `src/loomlab/vocabulary.rs`

**Key Components**:
- `UniversalConcept` enum: Product, Coproduct, Pullback, Pushout, Limit, Colimit, Adjunction, Monad, Functor, etc.
- `Adjunction` struct: Left/right adjoint functors with unit/counit and implications
- `VocabularyUnifier`: Maps domain concepts to universal categorical vocabulary
- `CrossDomainHypothesisGenerator`: Automatically generates hypotheses from correspondences

```
CombinatorialExplorer: {graph, tree, cycle, cut, matching}
AlgebraicExplorer:     {monoid, ring, semiring, group, morphism}
DataStructureExplorer: {tree, hash, heap, amortization}
                              │
                              ▼
                    Shared Functor Vocabulary:
                    {product, coproduct, limit, colimit, adjunction}
```

**Standard Adjunctions (implemented)**:
- Free ⊣ Forgetful: "Forgetting structure reveals underlying set"
- Tensor ⊣ Hom: "Currying optimization parameters"
- ∑ ⊣ Δ ⊣ ∏: "Coproduct/product decomposition"
- MST ⊣ TSP: "MST is left adjoint to TSP (lower bound)"

**Test Coverage**: 9 tests (all passing)

---

## Phase 6: Formal Certification (Optional) — PLANNED

**Detailed Plan**: See [PHASE_6_FORMAL_CERTIFICATION_PLAN.md](./PHASE_6_FORMAL_CERTIFICATION_PLAN.md)

**Key principle**: This is ONE verification backend, not a gatekeeper. Discoveries are valid at lower tiers.

### Foundation: Cook's Theory PV (2025 Research)

Based on [ECCC TR25-187](https://eccc.weizmann.ac.il/report/2025/187/):
> "The time complexity of arithmetic proofs is a uniform counterpart of propositional proof size."

Translation pipeline:
```
Hypothesis → IMP(PV) Program → Cook's Translation → Extended Frege → SAT Certificate
```

### 6.1 Core Types + IMP(PV) Language

**Files**: `src/loomlab/formal/mod.rs`, `types.rs`, `imp_pv.rs`

```rust
/// IMP(PV) - Restricted imperative language (P-time operations only)
pub struct IMPProgram {
    pub inputs: Vec<Variable>,
    pub body: Vec<IMPStatement>,
    pub output: Expression,
}

/// All loops must have polynomial bounds
pub enum IMPStatement {
    Assign { var: Variable, expr: Expression },
    BoundedFor { var: Variable, bound: PolynomialBound, body: Vec<IMPStatement> },
    If { cond: BoolExpr, then_branch: Vec<IMPStatement>, else_branch: Vec<IMPStatement> },
    Assert { cond: BoolExpr, tag: String },
}
```

### 6.2 Cook's Translation Pipeline

**Files**: `src/loomlab/formal/translation.rs`, `ssa.rs`, `vc_gen.rs`

```rust
pub struct CookTranslator {
    pub fn translate(&self, program: &IMPProgram, n: usize) -> PropFormula;
    pub fn to_cnf(&self, formula: &PropFormula) -> CNF;
}
```

Steps: Loop unfolding → SSA transformation → VC generation → Propositional encoding

### 6.3 Proof Systems + Certificates

**Files**: `src/loomlab/formal/extended_frege.rs`, `sat_backend.rs`, `drat.rs`

```rust
pub enum Certificate {
    SATCertificate { formula: CNF, witness_or_proof: SATWitness },
    EFCertificate { proof: Vec<ProofStep>, conclusion: PropFormula },
    Lean4Export { module_name: String, proof_term: String },
}
```

### 6.4 Algorithm-Specific Certifiers

**Files**: `src/loomlab/formal/certifiers/mst.rs`, `approximation.rs`

**Priority certifications**:
1. MST ≤ OPT ≤ 2·MST (metric TSP)
2. Greedy optimality for matroids
3. Christofides 3/2-approximation

### 6.5 Unprovability as Information

Per Chen-Li-Oliveira (2025): Many complexity lower bounds reduce to weak Pigeonhole Principle (unprovable in PV₁).

```rust
pub enum CertificationResult {
    Certified { proof: Proof, certificate: Certificate },
    ReducesToHard { target: HardProblem, reduction: Reduction, explanation: String },
    Unprovable { reason: UnprovabilityReason, weaker_theory: Option<String> },
    Inconclusive { progress: PartialProgress, suggestions: Vec<String> },
}

pub enum HardProblem {
    WeakPHP,      // Weak Pigeonhole Principle
    Ramsey,       // Ramsey-type statements
    Named(String),
}
```

### 6.6 When to Use Formal Certification

- Exporting pattern to MAE (production use)
- Publishing result (academic standard)
- Safety-critical applications

### 6.7 Lean4 Export (Optional)

Leverages existing `lean_transpiler` infrastructure for external verification

---

## Phase 8: Categorical Attention — APPROVED (Bertram Dec 4, 2025)

> **Design Document**: See `docs/ATTENTION_AS_ENDOFUNCTOR.md` for full details.

### 8.0 Core Principle: No-Neural Prohibition

> "Loom is a system for *formal reasoning*, not statistical approximation. Neural networks are black boxes that cannot provide proofs."
> — Bertram

**Rule**: We **discover** algorithms via Deduction and Abduction. We do **not train** them via Induction.

**Exception**: "Attention" as a *mathematical structure* (Endofunctor) is valid — but weights must be derived algebraically, never trained.

### 8.1 Mathematical Foundation (Phase A - APPROVED)

**Key Insight**: Attention weights are **algebraically derived** solutions to entropy-regularized optimal transport, NOT trained parameters.

**Files**: `src/loomlab/attention/` (to be created)

```rust
// Core categorical structures
pub struct ParaVect;              // 2-category of parametric morphisms
pub struct HeatKernel { t: f64 }  // exp(-tL) replaces softmax
pub struct GraphLaplacian;        // L = D - A for discrete graphs

// Typed attention (Bertram's refinement)
pub struct TypedAttention<const D: usize> {
    query: Covector<D>,   // X* (dual space)
    key: Vector<D>,       // X  (primal space)
    value: Vector<D>,
}
```

**Theoretical Basis**:
- Self-attention as **Endofunctor** in `Para(Vect)` ([arXiv 2501.02931](https://arxiv.org/html/2501.02931v1))
- Softmax = **Heat Kernel** `exp(-tΔ)` ([arXiv 2412.18288](https://arxiv.org/html/2412.18288v1))
- Entropy-regularized OT = **Sinkhorn** ([JMLR 23/20-277](https://jmlr.org/papers/v23/20-277.html))
- Hom(X,X) ≅ X* ⊗ X in **Compact Closed** categories ([nLab](https://ncatlab.org/nlab/show/compact+closed+category))

### 8.2 Heat Kernel Implementation (Bertram's Upgrade)

**Why Heat Kernel > Softmax**:
- Softmax is a heuristic activation
- Heat Kernel `exp(-tΔ)` is intrinsic to geometry (Riemannian/Finsler)
- Naturally encodes "reachability" and "clustering"
- **Proof**: Softmax(QK^T) converges to Heat Kernel as d → ∞

```rust
// In src/loomlab/attention/heat_kernel.rs
pub fn heat_kernel(laplacian: &Matrix, t: f64) -> Matrix {
    matrix_exp(-t * laplacian)  // exp(-tL)
}

pub fn graph_laplacian(adjacency: &Matrix) -> Matrix {
    let degree = adjacency.row_sums().as_diagonal();
    degree - adjacency  // L = D - A
}
```

### 8.3 Context Monad (Compositional Attention)

**The Monad**: `T(X) = Attention(X)` — "X weighted by context"

```rust
// In stdlib/categories/context.loom
structure ContextMonad (Ctx : Type) where
  T : Type → Type
  T A := (Ctx → Weight) × A

  pure : A → T A
  pure a := (λ _ => 1.0, a)

  bind : T A → (A → T B) → T B
  bind (w_a, a) f :=
    let (w_b, b) := f a
    (λ ctx => w_a ctx * w_b ctx, b)
```

**Benefit**: Write "normal" code that automatically attends to relevant context.

### 8.4 Discrete Graph Reliability (Bertram's Mitigation)

**Problem**: Algebraic derivation assumes smooth metrics. Discrete graphs are NOT smooth.

**Solution**: Use **Graph Laplacian** (discrete analog of ∇²) + **Discrete Morse Theory**.

```
Q := ∇_discrete(cost) = L · cost_vector
K := adjacency_weights
```

**Stability Guarantees**:
- Laplacian eigenvalues are non-negative
- Heat kernel entries decay exponentially with graph distance
- No smoothness assumption required

### 8.5 TSP Integration

Enhance Finsler bisection with categorical attention:

```
-- Q, K, V derived from Graph Laplacian, not trained
Q := graph_laplacian_gradient(costs)
K := adjacency_weights
V := transition_vectors

-- Attention weights = Heat Kernel diffusion
attention := exp(-t · L)

-- Soft city selection (Continuous Relaxation)
next_city := attend(Q, K, V)
```

**Target**: Close quality gap from 42% to <15% while maintaining O(n log n) complexity.

### 8.6 Implementation Roadmap

| Phase | Task | Status |
|-------|------|--------|
| 8.1 | Formalize `Para(Vect)` in category module | PLANNED |
| 8.1 | Define `Endofunctor` and `FreeMonad` | PLANNED |
| 8.2 | Implement `HeatKernel` (replace softmax) | PLANNED |
| 8.2 | Implement `GraphLaplacian` | PLANNED |
| 8.3 | Create `ContextMonad` in stdlib | PLANNED |
| 8.4 | Typed Q/K/V with dual space enforcement | PLANNED |
| 8.5 | TSP integration + benchmarks | PLANNED |

### 8.7 Success Metrics

| Metric | Current | Target |
|--------|---------|--------|
| TSP quality gap | 42% | <15% |
| Type safety | N/A | Compile-time Q/K dimension check |
| Attention derivation | N/A | 100% algebraic (no training) |
| Heat Kernel accuracy | N/A | Matches Sinkhorn to 1e-6 |

---

## Phase 7: Interactive REPL — COMPLETE

```
loomlab> analyze MetricTSP
Loading SRE Structure Graph...
Found 2 direct relaxations:
  1. MST (quality: 80%, polynomial) [Tier 2 verified]
  2. 1-Tree (quality: 99%, polynomial) [Tier 1 verified]

loomlab> explore random 10
Running random exploration (10 steps)...
Path: MetricTSP → MST → GraphicMatroid → Assignment → BipartiteGraph
Discovered 3 cross-domain connections
Generated 8 new hypotheses (Tier 0)

loomlab> promote all
Promoting hypotheses through confidence pipeline...
├─ 5/8 passed Tier 1 (random testing)
├─ 3/5 passed Tier 2 (SMT)
└─ 2 hypotheses now at Tier 2

loomlab> show strategies
Strategy performance (last 100 runs):
  1. CombinationSearch: 0.42 discoveries/run
  2. RelaxationWalk: 0.31 discoveries/run
  3. RandomExploration: 0.18 discoveries/run
  4. CrossDomainJump: 0.08 discoveries/run (high novelty)

loomlab> tune RandomExploration --domain-weight Algebra=2.0
Parameters updated. Next run will emphasize algebraic connections.
```

---

## Success Metrics

### Phase 1 (Foundation) ✓ COMPLETE
- [x] SRE Structure Graph with TSP family
- [x] Problem Decomposer generating hypotheses
- [x] CEGAR integration for verification
- [x] All tests passing (30+)

### Phase 2 (Problem-Space Exploration) ✓ COMPLETE (except 2.6)
- [x] Constraint Algebra: Problems as constraint sets
- [x] Multi-constraint relaxations: Power set exploration
- [x] Combination discovery: Christofides pattern found
- [x] Structure space navigation: Cross-domain links
- [x] Matroid detection: Full axiom testing, type classification
- [ ] Enhanced SMT encoding (2.6 PLANNED)
- [x] **KEY**: System *discovers* MST bound from first principles

### Phase 3 (Meta-Algorithmic Iteration) ✓ COMPLETE
- [x] DreamCoder Wake/Sleep cycle: `src/loomlab/dreamcoder.rs`
- [x] Strategy traces with abstraction extraction
- [x] MegaFunctor pattern compression
- [x] Library of Monsters: `src/loomlab/monsters.rs`
- [x] MonsterBreeder for adversarial instance generation
- [x] Integration tests: `tests/test_loomlab_phase3_integration.rs`

### Phase 4 (Graduated Confidence) ✓ COMPLETE
- [x] **Phase 4.1**: Tier 1 - Active Property Testing (Jenkins Refinement)
  - [x] ActiveInstanceGenerator with adaptive bias
  - [x] Acquisition functions (ExpectedImprovement, UCB, MaxEntropy)
  - [x] RobustnessMonitor (S-TaLiRo style)
  - [x] Thermodynamic temperature schedule (exploration → exploitation)
  - [x] Counterexample shrinking (retained from QuickCheck)
  - [x] Integration with MetaStrategyLearner for bias learning
- [x] **Phase 4.2**: Tier 2 - BMC Engine
  - [x] SMT encoding for bound hypotheses
  - [x] CEGAR loop for spurious elimination
  - [x] Theory selection (LIA, BV, Arrays)
  - [x] verify_with_hints() - uses Tier 1 boundary instances
- [x] **Phase 4.3**: Tier 3 + Pipeline Integration
  - [x] Proof sketch generation (templates)
  - [x] Literature matching (embedding search)
  - [x] VCG (Verification Condition Generation)
  - [x] TierAccumulator for information flow
  - [x] CLO24 barrier detection
  - [x] DreamCoderCycle save/load persistence
- [x] **Files**: `src/loomlab/confidence/`
  - [x] `tier1_active.rs`, `tier2_bmc.rs`, `tier3_sketch.rs`
  - [x] `pipeline.rs`, `barriers.rs`, `types.rs`, `mod.rs`
  - [x] `tests/test_pipeline_integration.rs`
- [ ] **Phase 4.4** (Optional): Tier 4 - Formal Verification
  - [ ] IMP(PV) translation
  - [ ] Lean4 export

### Phase 5 (Explorers) — RESUMING (Phase 4 complete)
- [x] **Phase 5.1**: Algebraic Explorer ✓ COMPLETE
  - [x] Group detection (S_n for TSP, symmetry reduction)
  - [x] Semiring detection (tropical → shortest path algorithms)
  - [x] Jenkins: Closed semirings for Kleene star
  - [x] Jenkins: Signature Matcher for structure detection
  - [x] Jenkins: Monoid-Tree synthesis for MapReduce
  - [x] Integration tests: `tests/test_loomlab_algebraic.rs`
- [x] **Phase 5.2a**: Data Structure Explorer (basic) ✓ COMPLETE
  - [x] Lower bounds library (comparison sort Ω(n log n), etc.)
  - [x] Data structure profiles (Hash, BST, Heap, Union-Find)
  - [x] Operation mix analysis
  - [x] Hash vs Tree trade-off detection
  - [x] Integration tests in module
- [x] **Phase 4 complete** — Graduated Confidence Pipeline done
- [x] **Phase 5.2b**: Data Structure Explorer (complete) ✓ COMPLETE
  - [x] Amortization detection (AmortizationDetector, pattern analysis)
  - [x] Persistence patterns (PersistenceDetector, HAMT/Rope/FingerTree)
- [x] **Phase 5.3**: Cross-Domain Vocabulary ✓ COMPLETE
  - [x] Shared functor vocabulary (UniversalConcept enum, VocabularyUnifier)
  - [x] Automatic cross-domain hypothesis generation (CrossDomainHypothesisGenerator)
  - [x] Standard adjunctions (Free ⊣ Forgetful, Tensor ⊣ Hom, MST ⊣ TSP)

### Phase 6 (Formal Certification)
- [ ] IMP(PV) as optional backend
- [ ] Cook's Translation implementation
- [ ] MAE export for Tier 4 patterns

### Phase 7 (Interactive) ✓ COMPLETE
- [x] REPL functional (`loom lab` command)
- [x] Strategy tuning interface
- [x] Command history tracking
- [ ] Session recording (future enhancement)

### Phase 8 (Categorical Attention) — APPROVED (Bertram Dec 4, 2025)
- [ ] **Phase 8.1**: Mathematical Foundation
  - [ ] Formalize `Para(Vect)` in category module
  - [ ] Define `Endofunctor` and `FreeMonad` constructions
  - [ ] Implement `HeatKernel` (replacing softmax)
  - [ ] Implement `GraphLaplacian` for discrete graphs
- [ ] **Phase 8.2**: Type-Safe Attention
  - [ ] Typed Q/K/V (Q ∈ X* dual, K ∈ X primal)
  - [ ] Compile-time dimension checking
- [ ] **Phase 8.3**: Context Monad
  - [ ] Create `ContextMonad` in stdlib/categories
  - [ ] Implement `bind` for attention weight propagation
- [ ] **Phase 8.4**: TSP Integration
  - [ ] Derive Q, K, V from Graph Laplacian
  - [ ] Benchmark quality improvement (target: <15% gap)
  - [ ] Prove bounds via spectral graph theory
- **Design Doc**: `docs/ATTENTION_AS_ENDOFUNCTOR.md`
- **Key Insight**: Attention = entropy-regularized OT = Heat Kernel diffusion

---

## Relationship to MAE

```
┌─────────────────────────────────────────────────────────────┐
│                         LoomLab                             │
│  (Research/Discovery - finds NEW patterns)                  │
│                                                             │
│  • UNCONSTRAINED exploration                                │
│  • Meta-algorithmic iteration (improve HOW we discover)     │
│  • Graduated confidence (Tier 0-4)                          │
│  • Formal verification optional, not required               │
│                                                             │
│  Output: Hypotheses at various confidence levels            │
└─────────────────────────────┬───────────────────────────────┘
                              │
                              ▼ Export Tier 3+ patterns
┌─────────────────────────────────────────────────────────────┐
│                          MAE                                │
│  (Production Compiler - applies KNOWN patterns)             │
│                                                             │
│  • Fast pattern matching against PCG                        │
│  • Only uses high-confidence patterns                       │
│  • Deterministic, production-grade                          │
│                                                             │
│  Requires: Tier 3+ confidence for safety                    │
└─────────────────────────────────────────────────────────────┘
```

---

## Appendix A: Key Design Decisions

### Decision 1: Exploration First, Verification Later

**Principle**: Don't constrain hypothesis generation. Let exploration be maximally free. Verification is a separate concern that happens downstream.

**Implication**: IMP(PV) and formal methods are ONE certification option, not a requirement or gatekeeper.

### Decision 2: Meta-Algorithmic Focus

**Principle**: The ability to improve HOW we discover is more valuable than any single discovery.

**Implementation**: Track strategy performance, tune parameters, learn from history.

### Decision 3: Barriers as Information

**Principle**: When exploration hits a fundamental barrier (e.g., pigeonhole-equivalent), this is *interesting data* about problem structure, not a failure.

**Implementation**: Log barriers, continue exploration in other directions.

### Decision 4: Graduated Confidence

**Principle**: Not all hypotheses need formal proofs. Tier 1-2 confidence is useful for guiding exploration even if never formally verified.

---

## Appendix B: Files Reference

| File | Purpose | Status |
|------|---------|--------|
| `src/sre/graph.rs` | SRE Structure Graph | ✓ |
| `src/sre/constraint_algebra.rs` | Constraint algebra | ✓ |
| `src/loomlab/mod.rs` | LoomLab module exports | ✓ |
| `src/loomlab/decomposer.rs` | Problem Decomposer, combinations, navigation | ✓ |
| `src/loomlab/cegis.rs` | CEGAR verification loops | ✓ |
| `src/loomlab/solver.rs` | Z3 integration | ✓ |
| `src/loomlab/matroid.rs` | Matroid detection (Phase 2.5) | ✓ |
| `src/loomlab/dreamcoder.rs` | DreamCoder Wake/Sleep (Phase 3) | ✓ |
| `src/loomlab/monsters.rs` | Library of Monsters (Phase 3) | ✓ |
| `src/loomlab/explorer.rs` | Combinatorial Explorer | ✓ |
| `src/loomlab/transport.rs` | Categorical Transport | ✓ |
| `src/loomlab/ilp.rs` | Inductive Logic Programming | ✓ |
| `src/loomlab/prober.rs` | Feature probing | ✓ |
| `src/loomlab/ledger.rs` | Conjecture ledger | ✓ |
| `tests/test_loomlab_matroid.rs` | Matroid detection tests | ✓ |
| `tests/test_loomlab_phase3_integration.rs` | Phase 3 integration tests | ✓ |
| `src/loomlab/algebraic.rs` | Algebraic Explorer (Phase 5.1) | ✓ |
| `tests/test_loomlab_algebraic.rs` | Algebraic Explorer tests | ✓ |
| `src/loomlab/datastructure.rs` | Data Structure Explorer (Phase 5.2 complete) | ✓ |
| `src/loomlab/confidence/mod.rs` | Confidence pipeline module (Phase 4) | PLANNED |
| `src/loomlab/confidence/tier1_active.rs` | Active Property Testing (Phase 4.1 - Jenkins) | PLANNED |
| `src/loomlab/confidence/tier2_bmc.rs` | BMC engine (Phase 4.2) | PLANNED |
| `src/loomlab/confidence/tier3_sketch.rs` | Proof sketch engine (Phase 4.3) | PLANNED |
| `src/loomlab/confidence/tier4_formal.rs` | Formal verifier (Phase 4.4) | PLANNED |
| `src/loomlab/confidence/pipeline.rs` | Pipeline orchestration (Phase 4.3) | PLANNED |
| `src/loomlab/confidence/barriers.rs` | Barrier detection (Phase 4.3) | PLANNED |
| `tests/test_tier1_active.rs` | Active Property Testing tests | PLANNED |
| `tests/test_tier2_bmc.rs` | BMC tests | PLANNED |
| `tests/test_tier3_sketch.rs` | Proof sketch tests | PLANNED |
| `tests/test_pipeline_integration.rs` | Pipeline integration tests | PLANNED |
| `tests/test_barriers.rs` | Barrier detection tests | PLANNED |
| `src/loomlab/attention/mod.rs` | Categorical Attention module (Phase 8) | PLANNED |
| `src/loomlab/attention/heat_kernel.rs` | Heat Kernel implementation (Phase 8.2) | PLANNED |
| `src/loomlab/attention/graph_laplacian.rs` | Graph Laplacian for discrete graphs (Phase 8.2) | PLANNED |
| `src/loomlab/attention/typed_attention.rs` | Type-safe Q/K/V (Phase 8.2) | PLANNED |
| `stdlib/categories/context.loom` | Context Monad (Phase 8.3) | PLANNED |
| `docs/ATTENTION_AS_ENDOFUNCTOR.md` | Phase 8 design document | ✓ |
| `docs/TSP_STATE_OF_THE_ART_ATTACK_PLAN.md` | TSP strategy (Bertram approved) | ✓ |

---

## Appendix C: Research References

1. **Feasible Mathematics**: Li, "An Introduction to Feasible Mathematics and Bounded Arithmetic for Computer Scientists" (2025)
2. **Reverse Mathematics of Complexity**: Chen, Li, Oliveira, "Reverse Mathematics of Complexity Lower Bounds" (2024)
3. **Held-Karp Bound**: [The Traveling-Salesman Problem and Minimum Spanning Trees](https://doi.org/10.1287/opre.18.6.1138)
4. **Christofides Algorithm**: [Worst-Case Analysis of a New Heuristic for TSP](https://apps.dtic.mil/sti/citations/ADA025602)
5. **CEGAR**: [Counterexample-Guided Abstraction Refinement](https://link.springer.com/chapter/10.1007/10722167_15)
6. **Matroid Theory**: [Matroid Theory, Oxley](https://oxford.universitypressscholarship.com/)
7. **Self-Attention as Endofunctor**: [arXiv 2501.02931](https://arxiv.org/html/2501.02931v1) - Categorical framework for transformers (Phase 8)
8. **Attention as Heat Diffusion**: [arXiv 2412.18288](https://arxiv.org/html/2412.18288v1) - Drift-diffusion equation (Phase 8)
9. **Entropy-Regularized OT**: [JMLR 23/20-277](https://jmlr.org/papers/v23/20-277.html) - Sinkhorn complexity (Phase 8)
10. **Compact Closed Categories**: [nLab](https://ncatlab.org/nlab/show/compact+closed+category) - Dual objects, internal hom (Phase 8)
11. **Discrete Morse Theory**: [Wikipedia](https://en.wikipedia.org/wiki/Discrete_Morse_theory) - Gradient fields on graphs (Phase 8)
12. **Topos of Transformers**: [arXiv 2403.18415](https://arxiv.org/html/2403.18415v2) - Higher-order reasoning (Phase 8)

---

## Appendix D: Theoretical Foundation (Informational)

### Cook's Theory PV and Feasible Mathematics

The book by Jiatu Li establishes that **polynomial-time computation ↔ feasible mathematical proof** (Theory PV). Key insights:

1. **BHK Interpretation**: Proving ∀x∃y.φ(x,y) requires constructing y from x
2. **IMP(PV)**: Structured imperative language guaranteeing polynomial time by construction
3. **Cook's Translation**: PV proofs ↔ Extended Frege proofs ↔ SAT

### Relevance to LoomLab

- **Not a constraint**: LoomLab explores freely; PV is one optional certification backend
- **Barrier understanding**: CLO24 shows many lower bounds ≡ weak pigeonhole (unprovable in PV₁)
- **What LoomLab CAN discover**: Approximation algorithms, FPT algorithms, greedy-optimal structures
- **What requires other methods**: Lower bounds needing counting arguments

This theoretical foundation informs our understanding but does not constrain our exploration.

---

## Appendix E: Architectural Unifications (Jenkins Review v2)

### Unification 1: Conjecture Ledger as Preorder E-Graph

**Insight**: The Conjecture Ledger should BE an E-Graph, not a separate structure.

A conjecture `A ≤ B` is a directed edge representing an inequality relation. Using `egg` with preorder semantics:
- If we prove `A ≤ B` and `B ≤ C`, congruence closure deduces `A ≤ C` automatically
- Transitivity is FREE

```rust
/// E-Graph extended for preorder relations (not just equality)
pub struct ConjectureLedger {
    /// egg-style e-graph with directed inequality edges
    egraph: PreorderEGraph,

    /// Conjectures indexed by confidence tier
    by_tier: HashMap<u8, Vec<ConjectureId>>,
}

impl ConjectureLedger {
    /// Add conjecture: Opt(A) ≤ Opt(B)
    pub fn add_inequality(&mut self, lower: &str, upper: &str, evidence: Evidence);

    /// Query: Does A ≤ C follow from known inequalities?
    pub fn query_transitive(&self, lower: &str, upper: &str) -> Option<ProofPath>;

    /// Congruence: If f preserves order and A ≤ B, then f(A) ≤ f(B)
    pub fn propagate_monotonic(&mut self, functor: &MonotonicFunctor);
}
```

**Research basis**: [egg library](https://dl.acm.org/doi/10.1145/3434304), [Egglog with lattices](https://www.philipzucker.com/notes/Languages/egglog/)

### Unification 2: DreamCoder Wake/Sleep for Strategy Evolution

**Concrete implementation for Loom**:

```
┌─────────────────────────────────────────────────────────────────────┐
│                    DREAMCODER CYCLE                                  │
├─────────────────────────────────────────────────────────────────────┤
│                                                                      │
│  WAKE PHASE (Exploration)                                            │
│  ─────────────────────────                                           │
│  • CombinatorialExplorer runs on TSP, MaxCut, etc.                  │
│  • Records traces: [Relax(Ham) → Solve(MST) → Combine(PM)]          │
│  • Tags: which traces led to verified hypotheses                     │
│                                                                      │
│  SLEEP PHASE 1: Abstraction                                          │
│  ───────────────────────────                                         │
│  • MetaStrategyLearner analyzes successful traces                    │
│  • E-graph matching finds common subsequences                        │
│  • Compresses into Mega-Functors:                                    │
│      [Relax(Ham), Solve(MST)] → "MST_Bound_Tactic"                  │
│      [MST, Combine(PM)]       → "Christofides_Tactic"               │
│  • Adds new Functors to SRE Catalog                                  │
│                                                                      │
│  SLEEP PHASE 2: Dreaming                                             │
│  ───────────────────────────                                         │
│  • Neural policy trained on replayed + fantasy traces                │
│  • Learns: "When structure looks like X, try Tactic Y"               │
│                                                                      │
│  RESULT: System builds its own algorithm library from atomic moves   │
└─────────────────────────────────────────────────────────────────────┘
```

```rust
pub struct DreamCoderCycle {
    /// Recorded traces from wake phase
    traces: Vec<DiscoveryTrace>,

    /// Learned strategy fragments (grows via abstraction)
    library: StrategyLibrary,

    /// Neural search policy (optional, for dreaming phase)
    policy: Option<SearchPolicy>,
}

pub struct DiscoveryTrace {
    problem: String,
    steps: Vec<StrategyStep>,  // e.g., [Relax(Ham), Solve(MST)]
    outcome: TraceOutcome,     // Verified, Refuted, Inconclusive
    confidence_tier: u8,
}

impl DreamCoderCycle {
    /// Wake: Record a discovery attempt
    pub fn record_trace(&mut self, trace: DiscoveryTrace);

    /// Sleep 1: Extract common patterns via E-graph anti-unification
    pub fn abstraction_sleep(&mut self) -> Vec<MegaFunctor>;

    /// Sleep 2: Train policy on traces (optional)
    pub fn dreaming_sleep(&mut self);

    /// Generate strategy using learned library
    pub fn synthesize_strategy(&self, problem: &str) -> ExplorationStrategy;
}
```

**Research basis**: [DreamCoder (PLDI 2021)](https://dl.acm.org/doi/10.1145/3453483.3454080)

### Unification 3: Monster Breeder (Adversarial Instance Generation)

**Insight**: Use the DUAL of the Discovery Engine.

- **Discovery**: Given Graph G, find Algorithm A that solves it
- **Adversary**: Given Algorithm A, find Graph G where A performs worst

```rust
pub struct MonsterBreeder {
    /// SMT solver in optimization mode
    solver: Z3Optimizer,

    /// Known algorithms to stress-test
    algorithms: Vec<Algorithm>,
}

impl MonsterBreeder {
    /// Generate worst-case instance for algorithm A
    /// Maximize: gap(A(G), OPT(G))
    pub fn breed_monster(&self, algorithm: &Algorithm, n: usize) -> Monster {
        // Encode: ∃G: maximize |A(G) - LowerBound(G)|
        // Subject to: G is valid graph of size n
        let formula = self.encode_adversarial(algorithm, n);
        self.solver.maximize(formula)
    }

    /// Co-evolutionary loop: breed monster, improve algorithm, repeat
    pub fn adversarial_evolution(&mut self, generations: usize) {
        for _ in 0..generations {
            // 1. Breed monsters against current best algorithms
            let new_monsters = self.breed_against_all();

            // 2. Add to Library of Monsters
            self.library.extend(new_monsters);

            // 3. Discovery engine tries to find better algorithms
            // (fed back to MetaStrategyLearner)
        }
    }
}
```

**Research basis**: [CEGIS for Z3](https://github.com/marcelwa/CEGIS), [EALG adversarial generation](https://arxiv.org/html/2506.02594)

---

## Appendix F: Updated Research References

### Core Systems
7. **DreamCoder**: Ellis et al., [Bootstrapping Inductive Program Synthesis with Wake-Sleep Library Learning](https://dl.acm.org/doi/10.1145/3453483.3454080) (PLDI 2021)
8. **egg**: Willsey et al., [Fast and Extensible Equality Saturation](https://dl.acm.org/doi/10.1145/3434304) (POPL 2021)
9. **Egglog**: [Datalog with lattices and equality](https://www.philipzucker.com/notes/Languages/egglog/)
10. **Popper**: Cropper & Morel, [Learning Programs by Learning from Failures](https://link.springer.com/article/10.1007/s10994-021-06089-1) (Machine Learning 2021)

### Adversarial & Verification
11. **CEGIS for Z3**: [Counter-Example Guided Inductive Synthesis](https://github.com/marcelwa/CEGIS)
12. **EALG**: [Evolutionary Adversarial Generation](https://arxiv.org/html/2506.02594) (2025)
13. **I4**: [Incremental Inference of Inductive Invariants](https://web.eecs.umich.edu/~manosk/assets/papers/i4-hotos19.pdf)

### Human-AI Discovery
14. **DeepMind + Mathematicians**: Davies et al., [Advancing Mathematics by Guiding Human Intuition with AI](https://www.nature.com/articles/s41586-021-04086-x) (Nature 2021)
15. **Lean Copilot**: [LLMs as Copilots for Theorem Proving](https://leandojo.org/leancopilot.html)

### Complexity & Barriers
16. **Algebrization Barrier**: Aaronson & Wigderson, [A New Barrier in Complexity Theory](https://www.scottaaronson.com/papers/alg.pdf)
17. **URSA**: [SAT-based Reductions between NP-complete Problems](https://arxiv.org/html/2511.18639v1) (2025)

### Algebraic Structures & Optimization
18. **Tropical Semirings**: [Tropical Semirings for Shortest Paths](https://en.wikipedia.org/wiki/Tropical_semiring) - (min, +) semiring determines Bellman-Ford/Dijkstra optimality
19. **GTOA Algorithm**: Group Theory for Optimization - symmetry reduction via quotient spaces
20. **Kleene Algebras**: [Path Regular Expressions](https://en.wikipedia.org/wiki/Kleene_algebra) - closed semirings enable a* = 1 ⊕ a ⊕ a² ⊕ ...
21. **Davies DeepMind**: [AI-Guided Intuition in Mathematics](https://www.nature.com/articles/s41586-021-04086-x) - using ML to suggest conjectures

// docs\MAE_IMPLEMENTATION_PLAN.md
## Executive Summary

MAE (Meta-Algorithmic Engine) is Loom's production-grade optimizer that applies **known structural representations** to transform programs. Unlike LoomLab (which discovers new representations), MAE is deterministic, fast, and focused on **applying** verified optimizations.

**Core Function**: Given a computation, find the best **equivalent** or **permissible** representation using the Structural Representation Engine (SRE), then apply the optimal algorithm for that representation.

**Shared Infrastructure**: MAE and LoomLab share the **Structural Representation Engine (SRE)** - see `docs/SRE_ARCHITECTURE.md`. SRE handles finding representations across all mathematical structure types (algebraic, topological, metric, order-theoretic, categorical, measure-theoretic, differential, etc.).

```
┌─────────────────────────────────────────────────────────────────┐
│                         MAE Pipeline                            │
│                                                                 │
│  Source → Parse → PCG → SRE Query → Best Rep → Algorithm → Gen │
│                           ↑                                     │
│                    SRE (Shared)                                 │
│            (Structure Catalog + Embedders)                      │
└─────────────────────────────────────────────────────────────────┘
```

**Key Distinction**:
- **Equivalent representations**: Isomorphic structures (exact, no information loss)
- **Permissible representations**: Structure-preserving embeddings (bounded distortion → approximation factor)

---

## Current State Assessment

### What Exists

| Component | Status | Location |
|-----------|--------|----------|
| Parser | ✅ Working | `src/parser/` |
| PCG Builder | ✅ Working | `src/pcg/` |
| MasterGraph | ✅ Basic structure | `src/master_graph/` |
| E-graph/egg | ✅ Integrated | `src/egraph/` |
| Categorical Elaboration | ✅ Working | `src/compiler/categorical_elaboration.rs` |
| Pattern Registry | 🔶 Partial | MasterGraph has patterns, no query engine |
| Pattern Matching | 🔶 Partial | Basic structure, needs PCG integration |
| Transformation Engine | 🔶 Partial | E-graph rewrites exist, not connected |
| Complexity Model | ✅ Working | `ComplexityModel` in MasterGraph |

### What's Missing

1. **Pattern Query Engine**: Fast lookup of applicable patterns given PCG structure
2. **Precondition Checker**: Verify pattern preconditions against actual code
3. **Transformation Pipeline**: Connect pattern → e-graph rewrite → codegen
4. **Algorithm Selection**: Choose best algorithm based on complexity model
5. **Proof/Certificate Generation**: Optional correctness certificates

---

## Architecture (v2 - SRE Integration)

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                         MAE Architecture v2                                 │
├─────────────────────────────────────────────────────────────────────────────┤
│                                                                             │
│  ┌─────────────┐                                                            │
│  │   Source    │                                                            │
│  │   (.loom)   │                                                            │
│  └──────┬──────┘                                                            │
│         │                                                                   │
│         ▼                                                                   │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │                         PCG Builder                                  │   │
│  │  (Existing: src/pcg/)                                               │   │
│  └──────────────────────────────┬──────────────────────────────────────┘   │
│                                 │                                           │
│                                 ▼                                           │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │            STRUCTURAL REPRESENTATION ENGINE (SRE)                    │   │
│  │                      (Shared with LoomLab)                           │   │
│  │                                                                      │   │
│  │  ┌───────────────┐    ┌───────────────┐    ┌───────────────┐       │   │
│  │  │  Structure    │    │   Embedding   │    │  Distortion   │       │   │
│  │  │   Catalog     │    │    Engine     │    │   Analyzer    │       │   │
│  │  └───────────────┘    └───────────────┘    └───────────────┘       │   │
│  │                                                                      │   │
│  │  Finds: Equivalent reps (isomorphic)                                │   │
│  │         Permissible reps (bounded distortion)                       │   │
│  │                                                                      │   │
│  │  Across: Algebraic | Topological | Metric | Order | Categorical     │   │
│  │          Measure | Graph | Event | Differential | Higher-order      │   │
│  └──────────────────────────────┬──────────────────────────────────────┘   │
│                                 │                                           │
│                                 ▼                                           │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │                      Algorithm Selector                              │   │
│  │                                                                      │   │
│  │  Given: Multiple applicable patterns                                 │   │
│  │  Select: Best one based on ComplexityModel + input size estimate    │   │
│  └──────────────────────────────┬──────────────────────────────────────┘   │
│                                 │                                           │
│                                 ▼                                           │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │                    Transformation Engine                             │   │
│  │                                                                      │   │
│  │  ┌───────────────┐    ┌───────────────┐    ┌───────────────┐       │   │
│  │  │ E-graph       │───▶│ Rewrite       │───▶│ Extract       │       │   │
│  │  │ Builder       │    │ Application   │    │ Optimized     │       │   │
│  │  └───────────────┘    └───────────────┘    └───────────────┘       │   │
│  └──────────────────────────────┬──────────────────────────────────────┘   │
│                                 │                                           │
│                                 ▼                                           │
│  ┌─────────────────────────────────────────────────────────────────────┐   │
│  │                         Codegen                                      │   │
│  │  (Existing: src/codegen/)                                           │   │
│  └─────────────────────────────────────────────────────────────────────┘   │
│                                                                             │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Phase 1: SRE Core + Basic Embedders (Week 1-2)

### Goal
Build the shared SRE infrastructure with initial embedders for common structures.

### 1.0 SRE Core (Shared Infrastructure)

```rust
// src/sre/mod.rs - Structural Representation Engine

/// The core SRE shared by MAE and LoomLab
pub struct SRE {
    /// Catalog of known mathematical structures
    structure_catalog: StructureCatalog,

    /// Embedding engines per structure type
    embedders: HashMap<StructureType, Box<dyn Embedder>>,

    /// Information-theoretic distortion analyzer
    distortion_analyzer: DistortionAnalyzer,

    /// Algorithm registry (algorithms available per structure)
    algorithm_registry: AlgorithmRegistry,
}

/// All supported structure types
pub enum StructureType {
    // Algebraic
    Magma, Semigroup, Monoid, Group, Ring, Field, Module, VectorSpace,
    // Order-theoretic
    Poset, Lattice, CompleteLattice, BooleanAlgebra,
    // Topological
    TopologicalSpace, MetricSpace, Manifold,
    // Metric/Geometric
    Euclidean, Hyperbolic, TreeMetric, Ultrametric,
    // Graph-theoretic
    Graph, DAG, Tree, PlanarGraph, BoundedTreewidth(u32),
    // Categorical
    Category, Functor, Adjunction,
    // Measure-theoretic
    MeasureSpace, ProbabilitySpace, EntropyStructure,
    // Differential
    SmoothManifold, LieGroup,
    // Higher-order combinations
    Custom(String),
}
```

### 1.1 Embedder Trait

```rust
/// Trait for structure-specific embedding engines
pub trait Embedder: Send + Sync {
    /// Attempt to embed computation into this structure
    fn try_embed(&self, computation: &Computation) -> Option<Embedding>;

    /// Compute distortion of an embedding
    fn compute_distortion(&self, embedding: &Embedding) -> f64;

    /// Check if embedding is equivalent (isomorphic) vs permissible (bounded distortion)
    fn is_equivalent(&self, embedding: &Embedding) -> bool {
        self.compute_distortion(embedding) == 0.0
    }
}

/// Result of embedding a computation into a structure
pub struct Embedding {
    pub source: Computation,
    pub target_structure: StructureType,
    pub mapping: EmbeddingMapping,
    pub distortion: f64,
    pub approximation_factor: f64, // 1.0 for equivalent, >1.0 for permissible
}
```

### 1.2 Structure Affinity (Fast Pre-Filter) [MANDATORY]

Before expensive embedding attempts, compute a fast fingerprint:

```rust
// src/sre/affinity.rs

use bitflags::bitflags;

bitflags! {
    /// Fast bitflags for structure filtering
    pub struct StructureFlags: u64 {
        const ALGEBRAIC     = 0b0000_0001;  // Has binary ops
        const MONOID        = 0b0000_0010;  // Has identity + associative op
        const GROUP         = 0b0000_0100;  // Has inverse
        const METRIC        = 0b0000_1000;  // Has distance-like ops
        const TREE          = 0b0001_0000;  // Tree-structured data flow
        const LATTICE       = 0b0010_0000;  // Has join/meet structure
        const EUCLIDEAN     = 0b0100_0000;  // Numeric with geometry
        const CATEGORICAL   = 0b1000_0000;  // Functor/morphism patterns
    }
}

/// Fast pre-filter: "What structures MIGHT this embed into?"
#[derive(Debug, Clone)]
pub struct StructureAffinity {
    /// Bitflags for O(1) filtering
    pub possible_structures: StructureFlags,

    /// Feature vector for similarity-based lookup
    pub feature_vector: [f32; 64],

    /// Quick complexity estimate
    pub estimated_complexity: ComplexityClass,
}

impl StructureAffinity {
    /// O(n) scan of PCG to compute affinity (MUST be fast)
    pub fn from_pcg(pcg: &PCG) -> Self {
        let mut flags = StructureFlags::empty();

        // Detect potential algebraic structure
        if pcg.has_binary_operations() {
            flags |= StructureFlags::ALGEBRAIC;
            if pcg.has_identity_element() {
                flags |= StructureFlags::MONOID;
            }
        }

        // Detect potential metric structure
        if pcg.has_distance_operations() || pcg.has_comparison_chains() {
            flags |= StructureFlags::METRIC;
        }

        // Detect tree structure in data flow
        if pcg.data_flow_is_tree() {
            flags |= StructureFlags::TREE;
        }

        // ... more detection

        Self {
            possible_structures: flags,
            feature_vector: Self::compute_feature_vector(pcg),
            estimated_complexity: Self::estimate_complexity(pcg),
        }
    }

    /// Quick filter before expensive embedding
    pub fn could_embed_into(&self, structure: StructureType) -> bool {
        self.possible_structures.contains(structure.required_flags())
    }
}
```

### 1.3 Feature Extraction from PCG

Full feature extraction (more expensive, only after affinity filter passes):

```rust
// src/sre/feature_extractor.rs

pub struct FeatureExtractor {
    /// Cache of already-extracted features
    cache: HashMap<PCGId, PCGFeatures>,
}

impl FeatureExtractor {
    /// Fast affinity computation (always do this first)
    pub fn compute_affinity(&self, pcg: &PCG) -> StructureAffinity {
        StructureAffinity::from_pcg(pcg)
    }

    /// Full feature extraction (only if affinity suggests potential)
    pub fn extract_features(&self, pcg: &PCG) -> PCGFeatures {
        if let Some(cached) = self.cache.get(&pcg.id) {
            return cached.clone();
        }

        let features = PCGFeatures {
            loops: self.extract_loops(pcg),
            operation_properties: self.extract_properties(pcg),
            data_flow: self.analyze_data_flow(pcg),
            complexity_hints: self.extract_complexity_hints(pcg),
        };

        self.cache.insert(pcg.id, features.clone());
        features
    }
}

/// Structural features extracted from a PCG
#[derive(Debug, Clone)]
pub struct PCGFeatures {
    pub loops: Vec<LoopFeature>,
    pub operation_properties: Vec<OperationProperty>,
    pub data_flow: DataFlowShape,
    pub complexity_hints: Vec<ComplexityHint>,
}
```

### 1.4 Tiered Verification [MANDATORY]

Escalate verification only when prior tiers pass:

```rust
// src/sre/tiered_verification.rs

pub enum VerificationTier {
    /// Tier 1: Structure affinity check (< 1ms)
    Affinity,

    /// Tier 2: Shallow embedding attempt (< 10ms)
    ShallowEmbedding,

    /// Tier 3: Full embedding with distortion (< 100ms)
    FullEmbedding,

    /// Tier 4: Formal proof verification (< 1s)
    ProofVerification,
}

pub struct TieredVerifier {
    proof_cache: PersistentProofCache,
}

impl TieredVerifier {
    pub fn verify_embedding(
        &self,
        pcg: &PCG,
        structure: StructureType,
    ) -> VerificationResult {
        // Tier 1: Affinity check
        let affinity = StructureAffinity::from_pcg(pcg);
        if !affinity.could_embed_into(structure) {
            return VerificationResult::Rejected(VerificationTier::Affinity);
        }

        // Tier 2: Shallow embedding
        if let Err(e) = self.shallow_embed(pcg, structure) {
            return VerificationResult::Rejected(VerificationTier::ShallowEmbedding);
        }

        // Tier 3: Full embedding with distortion
        let embedding = self.full_embed(pcg, structure)?;
        if embedding.distortion > MAX_PERMISSIBLE_DISTORTION {
            return VerificationResult::Rejected(VerificationTier::FullEmbedding);
        }

        // Tier 4: Proof verification (check cache first)
        if let Some(cached) = self.proof_cache.get(&embedding) {
            return VerificationResult::Verified(embedding, cached);
        }

        let proof = self.verify_preconditions(&embedding)?;
        self.proof_cache.store(&embedding, &proof);

        VerificationResult::Verified(embedding, proof)
    }
}
```

### 1.5 Persistent Proof Cache [MANDATORY]

Proofs persist across compilations:

```rust
// src/sre/proof_cache.rs

/// Proof cache that persists across compilations
pub struct PersistentProofCache {
    /// In-memory cache
    memory: HashMap<ProofKey, ProvenProperties>,

    /// On-disk backing store (project-level)
    storage: Option<ProofCacheStorage>,
}

#[derive(Hash, Eq, PartialEq)]
pub struct ProofKey {
    /// Function signature
    signature: String,

    /// Hash of implementation (invalidates on change)
    impl_hash: u64,

    /// Property being proven
    property: PropertyType,
}

impl PersistentProofCache {
    /// Check if property already proven
    pub fn get(&self, key: &ProofKey) -> Option<&ProvenProperties> {
        self.memory.get(key)
    }

    /// Store proof (memory + disk)
    pub fn store(&mut self, key: ProofKey, proof: ProvenProperties) {
        self.memory.insert(key.clone(), proof.clone());
        if let Some(storage) = &mut self.storage {
            storage.persist(&key, &proof);
        }
    }

    /// Load from disk on startup
    pub fn load_from_disk(project_path: &Path) -> Self {
        // Load .loom-cache/proofs.bin
    }
}
```

### 1.6 Failure Recovery [MANDATORY]

Clone-before-modify for safe fallback:

```rust
// src/mae/pipeline.rs

impl MAEPipeline {
    pub fn optimize(&mut self, pcg: PCG) -> Result<PCG, MAEError> {
        // MANDATORY: Fast path for trivial programs
        if self.is_trivial(&pcg) {
            return Ok(pcg);
        }

        // MANDATORY: Clone before any modification
        let original = pcg.clone();

        // Attempt optimization with panic recovery
        let result = std::panic::catch_unwind(AssertUnwindSafe(|| {
            self.optimize_inner(pcg)
        }));

        match result {
            Ok(Ok(optimized)) => Ok(optimized),
            Ok(Err(e)) => {
                // Optimization failed gracefully
                log::warn!("MAE optimization failed: {}, using original", e);
                Ok(original)
            }
            Err(_) => {
                // Panic during optimization
                log::error!("MAE panicked during optimization, using original");
                Ok(original)
            }
        }
    }

    fn is_trivial(&self, pcg: &PCG) -> bool {
        pcg.node_count() < 50 && pcg.max_loop_depth() == 0
    }
}
```

### 1.7 Optimization Hints (User Control)

Allow users to override MAE decisions:

```loom
-- Force a specific optimization
#[mae(force = "BinaryDecomposition")]
fn my_loop(k: Int) -> Point {
    // MAE will apply binary decomposition even if heuristics say no
}

-- Disable MAE for this function
#[mae(ignore)]
fn performance_critical() -> Int {
    // MAE will not touch this code
}

-- Hint about input size (helps algorithm selection)
#[mae(input_size = "large")]  -- or "small", "unknown"
fn process_data(data: List<T>) -> Result {
    // MAE will prefer algorithms optimal for large inputs
}
```

### Deliverables Phase 1
- [ ] `StructureAffinity` fast pre-filter with bitflags
- [ ] `FeatureExtractor` with caching
- [ ] `TieredVerifier` with 4-tier escalation
- [ ] `PersistentProofCache` with disk backing
- [ ] Failure recovery with clone-before-modify
- [ ] Optimization hint syntax parsing
- [ ] Fast path for trivial programs

---

## Phase 2: Representation Selection (Week 3)

### Goal
Choose the best representation when multiple structures apply.

### 2.1 SRE-Based Selection

```rust
// src/mae/representation_selector.rs

impl RepresentationSelector {
    /// Find optimal representation using SRE
    pub fn select_best(
        &self,
        pcg: &PCG,
        estimated_input_size: u64,
    ) -> Option<OptimalRepresentation> {
        // 1. Compute affinity to filter candidates
        let affinity = StructureAffinity::from_pcg(pcg);

        // 2. Try embeddings only for structures with affinity
        let candidates: Vec<_> = self.sre.structure_catalog
            .all_structures()
            .filter(|s| affinity.could_embed_into(*s))
            .filter_map(|structure| {
                self.sre.try_embed(pcg, structure).ok()
            })
            .collect();

        // 3. Rank by total cost: distortion + algorithm complexity
        candidates.into_iter()
            .map(|embedding| {
                let algo = self.sre.best_algorithm(&embedding, estimated_input_size);
                let total_cost = embedding.distortion_cost() + algo.complexity.evaluate(estimated_input_size);
                OptimalRepresentation { embedding, algo, total_cost }
            })
            .min_by(|a, b| a.total_cost.partial_cmp(&b.total_cost).unwrap())
    }
}
```

### 2.2 Pattern Matcher (Legacy Support)

For backward compatibility, also match against MasterGraph patterns:

```rust
// src/mae/pattern_matcher.rs

use crate::master_graph::{MasterGraph, PatternId, Pattern};
use super::feature_extractor::PCGFeatures;

/// Result of pattern matching
#[derive(Debug)]
pub struct PatternMatch {
    pub pattern_id: PatternId,
    pub confidence: f64,
    pub bindings: PatternBindings,
    pub unchecked_preconditions: Vec<Precondition>,
}

/// Variable bindings from pattern match
#[derive(Debug, Clone)]
pub struct PatternBindings {
    /// Maps pattern variables to PCG nodes
    pub node_bindings: HashMap<String, PCGNodeId>,

    /// Maps pattern type variables to concrete types
    pub type_bindings: HashMap<String, TypeId>,
}

pub struct PatternMatcher<'a> {
    master_graph: &'a MasterGraph,
}

impl<'a> PatternMatcher<'a> {
    pub fn new(master_graph: &'a MasterGraph) -> Self {
        Self { master_graph }
    }

    /// Find all potentially applicable patterns for given features
    pub fn find_candidates(&self, features: &PCGFeatures) -> Vec<PatternMatch> {
        let mut candidates = Vec::new();

        // Query patterns by structural features
        for pattern_id in self.query_by_features(features) {
            if let Some(pattern) = self.master_graph.get_pattern(pattern_id) {
                if let Some(match_result) = self.try_match(pattern, features) {
                    candidates.push(match_result);
                }
            }
        }

        // Sort by confidence
        candidates.sort_by(|a, b| b.confidence.partial_cmp(&a.confidence).unwrap());
        candidates
    }

    fn query_by_features(&self, features: &PCGFeatures) -> Vec<PatternId> {
        // Use MasterGraph query API
        let mut results = Vec::new();

        // If we have bounded loops with associative ops, check BinaryDecomposition
        if features.loops.iter().any(|l| matches!(l.bound_type, BoundType::Variable(_)))
            && features.operation_properties.iter().any(|p| matches!(p, OperationProperty::Associative(_)))
        {
            results.extend(self.master_graph.find_patterns_by_type("BinaryDecomposition"));
        }

        // Add more pattern queries based on features...

        results
    }

    fn try_match(&self, pattern: &Pattern, features: &PCGFeatures) -> Option<PatternMatch> {
        // Attempt to bind pattern variables to PCG features
        todo!()
    }
}
```

### 1.3 Precondition Checker

Verify pattern preconditions against actual code:

```rust
// src/mae/precondition_checker.rs

use crate::pcg::PCG;
use super::pattern_matcher::{PatternMatch, PatternBindings};

#[derive(Debug)]
pub enum PreconditionResult {
    Satisfied,
    Unsatisfied { reason: String },
    Unknown { requires: String },
}

pub struct PreconditionChecker<'a> {
    pcg: &'a PCG,
}

impl<'a> PreconditionChecker<'a> {
    pub fn new(pcg: &'a PCG) -> Self {
        Self { pcg }
    }

    /// Check all preconditions for a pattern match
    pub fn check_all(&self, pattern_match: &PatternMatch) -> Vec<(Precondition, PreconditionResult)> {
        pattern_match.unchecked_preconditions
            .iter()
            .map(|pre| (pre.clone(), self.check_one(pre, &pattern_match.bindings)))
            .collect()
    }

    fn check_one(&self, precondition: &Precondition, bindings: &PatternBindings) -> PreconditionResult {
        match precondition {
            Precondition::Associative(var) => {
                // Look up the bound node, check if operation is associative
                if let Some(node_id) = bindings.node_bindings.get(var) {
                    self.check_associativity(*node_id)
                } else {
                    PreconditionResult::Unknown {
                        requires: format!("Binding for {} not found", var)
                    }
                }
            }
            Precondition::NoInterIterationDeps(var) => {
                self.check_no_deps(bindings, var)
            }
            Precondition::BoundedBy(loop_var, bound_var) => {
                self.check_bounded(bindings, loop_var, bound_var)
            }
            // ... other preconditions
        }
    }

    fn check_associativity(&self, node_id: PCGNodeId) -> PreconditionResult {
        // Query MasterGraph for operation's algebraic properties
        todo!()
    }

    fn check_no_deps(&self, bindings: &PatternBindings, var: &str) -> PreconditionResult {
        // Analyze loop body for inter-iteration dependencies
        todo!()
    }

    fn check_bounded(&self, bindings: &PatternBindings, loop_var: &str, bound_var: &str) -> PreconditionResult {
        // Verify loop is bounded by the specified variable
        todo!()
    }
}
```

### Deliverables
- [ ] `FeatureExtractor` for PCG → features
- [ ] `PatternMatcher` for features → candidate patterns
- [ ] `PreconditionChecker` for pattern → verified/rejected
- [ ] Integration tests with Euler 220 example

---

## Phase 2: Algorithm Selection (Week 3)

### Goal
Choose the best algorithm when multiple patterns apply.

### 2.1 Complexity-Based Selection

```rust
// src/mae/algorithm_selector.rs

use crate::master_graph::{MasterGraph, AlgorithmId, ComplexityModel};
use super::pattern_matcher::PatternMatch;

pub struct AlgorithmSelector<'a> {
    master_graph: &'a MasterGraph,
}

impl<'a> AlgorithmSelector<'a> {
    /// Select best algorithm based on estimated input size
    pub fn select_best(
        &self,
        candidates: &[PatternMatch],
        estimated_input_size: u64,
    ) -> Option<&PatternMatch> {
        if candidates.is_empty() {
            return None;
        }

        // Get complexity models for each candidate
        let with_complexity: Vec<_> = candidates
            .iter()
            .filter_map(|c| {
                let algo_id = self.pattern_to_algorithm(c.pattern_id)?;
                let complexity = self.master_graph.get_algorithm_complexity(algo_id)?;
                Some((c, complexity))
            })
            .collect();

        // Evaluate each at estimated input size
        with_complexity
            .into_iter()
            .min_by(|(_, c1), (_, c2)| {
                let t1 = c1.evaluate(estimated_input_size);
                let t2 = c2.evaluate(estimated_input_size);
                t1.partial_cmp(&t2).unwrap()
            })
            .map(|(pattern, _)| pattern)
    }

    /// Estimate input size from PCG analysis
    pub fn estimate_input_size(&self, pcg: &PCG, bindings: &PatternBindings) -> u64 {
        // Look for bound variables, estimate based on type
        // For now, use a default
        1_000_000 // Default to 1M if unknown
    }

    fn pattern_to_algorithm(&self, pattern_id: PatternId) -> Option<AlgorithmId> {
        // Lookup in MasterGraph
        todo!()
    }
}
```

### 2.2 Crossover Point Detection

For patterns with different complexity classes, find where one becomes better:

```rust
impl AlgorithmSelector<'_> {
    /// Find the input size where algorithm A becomes better than B
    pub fn find_crossover(
        &self,
        algo_a: AlgorithmId,
        algo_b: AlgorithmId,
    ) -> Option<u64> {
        let c_a = self.master_graph.get_algorithm_complexity(algo_a)?;
        let c_b = self.master_graph.get_algorithm_complexity(algo_b)?;

        // Binary search for crossover point
        let mut lo = 1u64;
        let mut hi = 1_000_000_000u64;

        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            let t_a = c_a.evaluate(mid);
            let t_b = c_b.evaluate(mid);

            if t_a < t_b {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }

        Some(lo)
    }
}
```

### Deliverables
- [ ] `AlgorithmSelector` with complexity-based selection
- [ ] Crossover point detection
- [ ] Input size estimation heuristics
- [ ] Test with Euler 220 naive vs fast selection

---

## Phase 3: Transformation Engine (Week 4-5)

### Goal
Apply selected pattern transformation via e-graph rewrites.

### 3.1 Pattern to Rewrite Rules

Convert MasterGraph patterns to e-graph rewrite rules:

```rust
// src/mae/transformation_engine.rs

use egg::{rewrite, Rewrite, Pattern as EggPattern};
use crate::master_graph::Pattern;

pub struct TransformationEngine {
    /// E-graph for equality saturation
    egraph: EGraph<LoomLang, LoomAnalysis>,

    /// Active rewrite rules
    rewrites: Vec<Rewrite<LoomLang, LoomAnalysis>>,
}

impl TransformationEngine {
    pub fn new() -> Self {
        Self {
            egraph: EGraph::default(),
            rewrites: Vec::new(),
        }
    }

    /// Load a pattern as a rewrite rule
    pub fn load_pattern(&mut self, pattern: &Pattern, bindings: &PatternBindings) {
        // Convert pattern to egg rewrite
        let rewrite = self.pattern_to_rewrite(pattern, bindings);
        self.rewrites.push(rewrite);
    }

    /// Run equality saturation with loaded rules
    pub fn saturate(&mut self, pcg: &PCG) -> EGraph<LoomLang, LoomAnalysis> {
        // Convert PCG to e-graph representation
        let root = self.pcg_to_egraph(pcg);

        // Run equality saturation
        let runner = Runner::default()
            .with_egraph(self.egraph.clone())
            .run(&self.rewrites);

        runner.egraph
    }

    /// Extract optimized program from e-graph
    pub fn extract_best(&self, egraph: &EGraph<LoomLang, LoomAnalysis>) -> PCG {
        let extractor = Extractor::new(egraph, AstSize);
        let (best_cost, best_expr) = extractor.find_best(egraph.root());

        self.expr_to_pcg(best_expr)
    }

    fn pattern_to_rewrite(
        &self,
        pattern: &Pattern,
        bindings: &PatternBindings
    ) -> Rewrite<LoomLang, LoomAnalysis> {
        // Example: Binary decomposition pattern
        // From: fold(op, init, range(0, k))
        // To:   binary_decomp(op, init, k, precomputed_powers)

        // This is pattern-specific - each pattern type has its own rewrite
        todo!()
    }

    fn pcg_to_egraph(&mut self, pcg: &PCG) -> Id {
        // Convert PCG nodes to e-graph expressions
        todo!()
    }

    fn expr_to_pcg(&self, expr: RecExpr<LoomLang>) -> PCG {
        // Convert e-graph expression back to PCG
        todo!()
    }
}
```

### 3.2 Binary Decomposition Rewrite (Concrete Example)

```rust
// src/mae/rewrites/binary_decomposition.rs

/// Binary decomposition rewrite for Euler 220 and similar patterns
pub fn binary_decomposition_rewrite() -> Rewrite<LoomLang, LoomAnalysis> {
    rewrite!("binary-decomp";
        "(fold ?op ?init (range 0 ?k))" =>
        "(binary-decomp ?op ?init ?k)"
        if is_associative("?op")
        if is_power_of_two_friendly("?k")
    )
}

/// Condition: operation must be associative
fn is_associative(var: &str) -> impl Fn(&mut EGraph, Id, &Subst) -> bool {
    let var = var.parse().unwrap();
    move |egraph, _, subst| {
        let op_id = subst[var];
        // Query MasterGraph for associativity
        egraph[op_id].data.is_associative
    }
}
```

### 3.3 Transformation Pipeline

```rust
// src/mae/pipeline.rs

pub struct MAEPipeline {
    master_graph: MasterGraph,
    feature_extractor: FeatureExtractor,
    pattern_matcher: PatternMatcher,
    precondition_checker: PreconditionChecker,
    algorithm_selector: AlgorithmSelector,
    transformation_engine: TransformationEngine,
}

impl MAEPipeline {
    /// Full optimization pipeline
    pub fn optimize(&mut self, pcg: PCG) -> Result<PCG, MAEError> {
        // 1. Extract features
        let features = self.feature_extractor.extract(&pcg);

        // 2. Find candidate patterns
        let candidates = self.pattern_matcher.find_candidates(&features);

        // 3. Check preconditions
        let verified: Vec<_> = candidates
            .into_iter()
            .filter(|c| {
                let results = self.precondition_checker.check_all(c);
                results.iter().all(|(_, r)| matches!(r, PreconditionResult::Satisfied))
            })
            .collect();

        if verified.is_empty() {
            return Ok(pcg); // No applicable optimizations
        }

        // 4. Select best algorithm
        let input_size = self.algorithm_selector.estimate_input_size(&pcg, &verified[0].bindings);
        let best = self.algorithm_selector.select_best(&verified, input_size)
            .ok_or(MAEError::NoApplicablePattern)?;

        // 5. Apply transformation
        self.transformation_engine.load_pattern(
            self.master_graph.get_pattern(best.pattern_id).unwrap(),
            &best.bindings
        );
        let saturated = self.transformation_engine.saturate(&pcg);
        let optimized = self.transformation_engine.extract_best(&saturated);

        Ok(optimized)
    }
}
```

### Deliverables
- [ ] `TransformationEngine` with e-graph integration
- [ ] Binary decomposition rewrite (Euler 220)
- [ ] `MAEPipeline` connecting all components
- [ ] End-to-end test: Euler 220 naive → optimized

---

## Phase 4: Integration with Compiler (Week 6)

### Goal
Wire MAE into the existing compilation pipeline.

### 4.1 Compiler Integration Point

```rust
// src/compiler/mod.rs (modification)

impl Compiler {
    pub fn compile(&mut self, source: &str) -> Result<CompiledProgram, CompileError> {
        // Existing stages
        let ast = self.parse(source)?;
        let pcg = self.build_pcg(&ast)?;

        // NEW: MAE optimization pass
        let optimized_pcg = if self.optimization_level >= OptLevel::Mae {
            self.mae_pipeline.optimize(pcg)?
        } else {
            pcg
        };

        // Continue with codegen
        let code = self.codegen(&optimized_pcg)?;
        Ok(code)
    }
}
```

### 4.2 Optimization Levels

```rust
// src/compiler/config.rs

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum OptLevel {
    /// No optimization
    O0,

    /// Basic optimizations (constant folding, dead code)
    O1,

    /// Standard optimizations (inlining, loop opts)
    O2,

    /// Aggressive + MAE pattern matching
    O3,

    /// MAE only - pattern-based optimization
    Mae,
}
```

### 4.3 CLI Integration

```rust
// src/cli.rs (modification)

#[derive(Parser)]
pub struct CompileArgs {
    /// Input file
    #[arg(short, long)]
    input: PathBuf,

    /// Optimization level
    #[arg(short = 'O', long, default_value = "2")]
    opt_level: OptLevel,

    /// Enable MAE meta-algorithmic optimization
    #[arg(long)]
    mae: bool,

    /// Show MAE optimization report
    #[arg(long)]
    mae_report: bool,
}
```

### Deliverables
- [ ] MAE pass integrated into compiler pipeline
- [ ] Optimization level flags
- [ ] CLI flags for MAE control
- [ ] MAE optimization report output

---

## Phase 5: Validation & Benchmarking (Week 7-8)

### Goal
Validate correctness and measure performance improvement.

### 5.1 Correctness Testing

```rust
// tests/mae_correctness.rs

#[test]
fn test_euler220_equivalence() {
    let source = include_str!("fixtures/euler220.loom");

    // Compile without MAE
    let naive = compile(source, OptLevel::O2);

    // Compile with MAE
    let optimized = compile(source, OptLevel::Mae);

    // Test equivalence on multiple inputs
    for k in [100, 1000, 10000, 100000] {
        let naive_result = naive.run(k);
        let opt_result = optimized.run(k);
        assert_eq!(naive_result, opt_result, "Mismatch at k={}", k);
    }
}
```

### 5.2 Performance Benchmarking

```rust
// benches/mae_benchmarks.rs

use criterion::{criterion_group, criterion_main, Criterion, BenchmarkId};

fn euler220_benchmark(c: &mut Criterion) {
    let source = include_str!("fixtures/euler220.loom");
    let naive = compile(source, OptLevel::O2);
    let optimized = compile(source, OptLevel::Mae);

    let mut group = c.benchmark_group("euler220");

    for k in [1000, 10000, 100000, 1000000] {
        group.bench_with_input(BenchmarkId::new("naive", k), &k, |b, &k| {
            b.iter(|| naive.run(k))
        });

        group.bench_with_input(BenchmarkId::new("mae", k), &k, |b, &k| {
            b.iter(|| optimized.run(k))
        });
    }

    group.finish();
}

criterion_group!(benches, euler220_benchmark);
criterion_main!(benches);
```

### 5.3 MAE Report Generation

```rust
// src/mae/report.rs

#[derive(Debug)]
pub struct MAEReport {
    pub patterns_considered: Vec<PatternId>,
    pub patterns_rejected: Vec<(PatternId, String)>, // pattern, reason
    pub pattern_applied: Option<PatternId>,
    pub estimated_speedup: Option<f64>,
    pub transformation_time_ms: u64,
}

impl MAEReport {
    pub fn to_string(&self) -> String {
        let mut s = String::new();

        s.push_str("=== MAE Optimization Report ===\n\n");

        s.push_str(&format!("Patterns considered: {}\n", self.patterns_considered.len()));

        if !self.patterns_rejected.is_empty() {
            s.push_str("\nRejected patterns:\n");
            for (p, reason) in &self.patterns_rejected {
                s.push_str(&format!("  - {:?}: {}\n", p, reason));
            }
        }

        if let Some(applied) = self.pattern_applied {
            s.push_str(&format!("\nApplied pattern: {:?}\n", applied));
        }

        if let Some(speedup) = self.estimated_speedup {
            s.push_str(&format!("Estimated speedup: {:.1}x\n", speedup));
        }

        s.push_str(&format!("\nTransformation time: {}ms\n", self.transformation_time_ms));

        s
    }
}
```

### Deliverables
- [ ] Equivalence tests for transformations
- [ ] Criterion benchmarks
- [ ] MAE report generation
- [ ] Performance regression tests

---

## Timeline Summary

| Phase | Week | Focus | Key Deliverable |
|-------|------|-------|-----------------|
| 1 | 1-2 | Pattern Query Engine | Feature extraction + matching |
| 2 | 3 | Algorithm Selection | Complexity-based selection |
| 3 | 4-5 | Transformation Engine | E-graph rewrites |
| 4 | 6 | Compiler Integration | MAE in pipeline |
| 5 | 7-8 | Validation | Tests + benchmarks |

**Total**: ~8 weeks to production-ready MAE

---

## Success Criteria

### Minimum Viable Product
- [ ] Euler 220: naive → O(log k) automatic transformation
- [ ] Correct output for all test inputs
- [ ] At least 100x speedup for k=1M

### Full Success
- [ ] Multiple pattern types supported
- [ ] Clean integration with compiler
- [ ] MAE report for user visibility
- [ ] Benchmark suite passing
- [ ] Documentation complete

---

## Appendix A: Existing Code to Leverage

| Component | Location | How to Use |
|-----------|----------|------------|
| MasterGraph | `src/master_graph/` | Pattern registry, complexity models |
| PCG | `src/pcg/` | Program representation |
| E-graphs | `src/egraph/` | Equality saturation engine |
| Categorical Elaboration | `src/compiler/categorical_elaboration.rs` | Structure extraction |
| Cranelift Backend | `src/codegen/cranelift_backend.rs` | Final code generation |

## Appendix B: Pattern Format in MasterGraph

```rust
// Existing in src/master_graph/graph.rs
pub struct Pattern {
    pub name: String,
    pub pattern_type: String,
    pub applicability_conditions: Vec<String>,
    pub transformation_functor: Option<FunctorId>,
    pub complexity_improvement: String,
}
```

MAE needs to parse `applicability_conditions` into checkable `Precondition` enums.

## Appendix C: Connection to LoomLab

```
LoomLab                           MAE
   │                                │
   │  Discovers new patterns        │  Applies known patterns
   │                                │
   └──────────┬─────────────────────┘
              │
              ▼
         MasterGraph
       (Pattern Registry)
```

LoomLab populates MasterGraph. MAE consumes it. This separation keeps MAE fast and deterministic.

// docs\PHASE_24_BERTRAM_CONVERSATION.md
## Context

This document captures the conversation between Claude (Opus) and the user about the meta-algorithmic architecture for TSP discovery, which was then presented to Bertram (Gemini) for safety/formalization review.

---

## Part 1: Understanding the Vision

### The Core Insight (User's Clarification)

The user clarified that the vision is NOT about solutions flowing between representations simultaneously. It's about:

1. **Information flows through metrics**: An algorithm running on Representation A extracts metrics/information measures
2. **Controller decides**: These metrics inform an information-theoretic decision about when to switch
3. **Translation**: Information from Rep A is translated to parameters for Rep B
4. **Sequential**: Keep it sequential for tractability

Key quote from user:
> "It's not just about solutions flowing between representations. It's about metrics or other information measures extracted, in process, from one algorithm (or meta_algorithm) on one implementation, informing the algorithm(s) operating on the other representation(s)."

---

## Part 2: The Solomonoff Insight

The user emphasized that the metric-to-decision mapping can't be hardcoded:

> "This is where the Solomonoff or other inductive logic needs to come in to play. We don't want to restrict the exploration space because, lets face it CS and Mathematics barely knows what it's doing here. We want to allow it to make barely educated guesses at what might work."

The system should:
- Generate arbitrary hypotheses about when to switch
- Test them empirically
- Keep the ones that compress well (short programs that work)
- Prune the ones that don't pay rent

This is "learning without ML" - Solomonoff-style compression rather than parameter fitting.

---

## Part 3: Two-Stage Architecture

### The Separation of Concerns

User identified that we were conflating two distinct concerns:

**Stage 1: Discovery Engine (The Lab)**
- Input: Raw problem instances
- Process: Generate instances, run algorithms, extract metrics, find patterns
- Output: Component Catalog
  - Functors (algorithms + applicability conditions)
  - Restriction Maps (representation translations)
  - Morphisms (structure-preserving transforms)
  - Natural Transformations (functor-to-functor maps)
  - Performance Profiles

Stage 1 doesn't try to compose anything. It just discovers components.

**Stage 2: Meta-Programming Engine (The Meta-Lab)**
- Input: Component Catalog from Stage 1
- Process: Compose components into meta-algorithms, test compositions
- Output: Meta-Algorithm Library
  - Validated meta-algorithms
  - Composition patterns (what works)
  - Anti-patterns (what doesn't work)
  - Empirical usefulness scores

Stage 2 takes validated building blocks and tries to assemble them.

### Feedback Loop

```
Stage 2 → Stage 1: "I need a functor for case X"
Stage 1 → Stage 2: "Here's a new functor, try composing with it"
```

### Empirical Results About Usefulness

Stage 2 produces concrete data about which components are valuable:
- "Component C appears in 47 successful meta-algorithms"
- "Component D never composes usefully"
- "Gap: no good functor for almost-metric instances"

---

## Part 4: Hypothesis-Driven Switching

### Data Structures

```rust
struct SwitchingHypothesis {
    id: HypothesisId,
    condition: MetricCondition,  // WHEN to switch (can be arbitrarily complex)
    target_rep: RepId,           // WHERE to switch
    param_extraction: Vec<ParamExtraction>,  // WHAT to pass
    description_length: usize,   // Solomonoff: shorter = better
    times_triggered: usize,
    times_improved_discovery: usize,
}

enum MetricCondition {
    Threshold { metric: MetricId, op: Cmp, value: f64 },
    And(Box<MetricCondition>, Box<MetricCondition>),
    Or(Box<MetricCondition>, Box<MetricCondition>),
    ArbitraryLinearCombo { weights: Vec<f64>, threshold: f64 },
}
```

### Scoring (Solomonoff Flavor)

```rust
fn score_hypothesis(h: &SwitchingHypothesis) -> f64 {
    let success_rate = h.times_improved_discovery as f64 / h.times_triggered as f64;
    let complexity_penalty = 2.0_f64.powi(-(h.description_length as i32));
    success_rate * complexity_penalty
}
```

Simple hypotheses that work beat complex ones that work equally well.

### Generation Strategies (Wild Guesses)

1. **Random**: Pick arbitrary metric, threshold, target
2. **Mutation**: Take working hypothesis, tweak it
3. **Combination**: If H1 and H2 both work, try H1 AND H2
4. **Abstraction**: Common subpatterns become primitives (DreamCoder sleep)

---

## Part 5: Bertram's Response

Jenkins (Bertram's Architect persona) acknowledged the architecture:

> "Your instinct is correct. Sequential execution simplifies the feedback loop."

Bertram's summary:
- **Phase 1: Discovery (The Scientist)** - Find components
- **Phase 2: Meta-Programming (The Engineer)** - Compose components
- **Phase 3: Feedback (The Research Director)** - Analyze gaps, adjust discovery

Key insight from Bertram:
> "The Controller *is* the Meta-Programmer."

The HypothesisPool becomes the MetaAlgorithm pool. SwitchingHypothesis becomes MetaStep::SwitchRep.

---

## Summary for New Bertram Session

### What We're Building

A two-stage system for algorithmic discovery:

1. **Stage 1 (Discovery)**: Runs algorithms on TSP instances, extracts metrics, discovers "MegaFunctors" (compositional patterns), maps representation relationships. Outputs a Component Catalog.

2. **Stage 2 (Meta-Programming)**: Takes Component Catalog, generates wild guesses about how to compose components into meta-algorithms, tests them empirically, keeps compositions that compress well (Solomonoff-style).

### Key Principles

- **Sequential execution**: One representation at a time, controlled switching
- **Information-theoretic control**: Metrics from current algorithm inform switching decisions
- **Wild hypothesis generation**: Don't restrict the search space
- **Compression-based selection**: Keep short programs that work (Occam's razor via description length)
- **Empirical grounding**: Everything is tested, nothing is assumed

### Safety Properties to Verify

1. Bounded exploration (finite hypothesis budget per round)
2. Monotonic pruning (bad hypotheses get removed)
3. Description length grounding (can't generate infinitely complex hypotheses)
4. Fallback soundness (if no hypothesis matches, safe default)
5. Information preservation (param extraction doesn't lose information)