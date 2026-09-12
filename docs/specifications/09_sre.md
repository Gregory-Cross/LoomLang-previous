 // docs\specifications\09_sre.md

## Navigation


**Previous:** [Tooling & Reference](08_tooling_reference.md)

**Next:** [LoomLab](10_loomlab.md)

**Up:** [README](README.md)


---


## Table of Contents


1. [Overview](#1-overview)

2. [Architecture](#2-architecture)

3. [Structure Types](#3-structure-types)

4. [Fingerprinting](#4-fingerprinting)

5. [Distortion Analysis](#5-distortion-analysis)

6. [Structure Catalog](#6-structure-catalog)

7. [Integration](#7-integration)


---


## 1. Overview


The Structural Representation Engine (SRE) is shared core infrastructure used by both MAE (Meta-Algorithmic Engine) and LoomLab (Discovery Engine).


**Core Question:**

> Given a computation C, what mathematical structures can represent it, and which representation enables the most efficient algorithm?


### Key Concepts


| Concept | Definition |

|---------|------------|

| **Equivalent Representation** | Isomorphic embedding (distortion = 0) |

| **Permissible Representation** | Bounded distortion embedding |

| **Compression Gain** | Original complexity / Embedded complexity |

| **Semantic Mode** | Exact (distortion=0) or Approximate (bounded) |


### Design Principle


```

Structures unlock algorithms.

If C embeds into structure S, then C gains access to all O(S) algorithms.

```


**Example:**

- If a graph is a tree → O(n) DP instead of O(2^n)

- If an operation is associative → O(log n) parallel reduction

- If a metric is Euclidean → (1+ε)-approximation PTAS


---


## 2. Architecture


```

┌────────────────────────────────────────────────────────────────────┐

│                STRUCTURAL REPRESENTATION ENGINE                    │

│                                                                    │

│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐             │

│  │  Structure   │  │  Portfolio   │  │  Distortion  │             │

│  │   Catalog    │  │   Prober     │  │  Analyzer    │             │

│  └──────────────┘  └──────────────┘  └──────────────┘             │

│                                                                    │

│  Stage 1: Fingerprint (< 1ms)  - Rule out impossible matches      │

│  Stage 2: Kernel (< 10ms)      - Graph similarity estimate        │

│  Stage 3: Probes (< 50ms)      - Parallel structure tests         │

│  Stage 4: Full (as needed)     - VF2++ isomorphism verification   │

└────────────────────────────────────────────────────────────────────┘

```


### Implementation Files


| File | Lines | Purpose |

|------|-------|---------|

| `src/sre/mod.rs` | 248 | Main SRE struct, find_compatible_structures |

| `src/sre/structure_type.rs` | 344 | StructureType enum hierarchy |

| `src/sre/fingerprint.rs` | 414 | Fast pre-filter via WL colors |

| `src/sre/distortion.rs` | 304 | MDL-based distortion metrics |

| `src/sre/catalog.rs` | 348 | Algorithm registry per structure |

| `src/sre/prober.rs` | ~300 | Portfolio probing |

| `src/sre/graph.rs` | ~400 | Problem/structure graph representation |

| `src/sre/constraint_algebra.rs` | ~300 | Algebraic constraint system |


**Total:** ~3,972 lines


---


## 3. Structure Types


### Hierarchy


```rust

pub enum StructureType {

    Algebraic(AlgebraicStructure),

    Order(OrderStructure),

    Metric(MetricStructure),

    Graph(GraphStructure),

    Categorical(CategoricalStructure),

    Measure(MeasureStructure),

}

```


### 3.1 Algebraic Structures


```

Magma → Semigroup → Monoid → Group → AbelianGroup

                  ↘

              Ring → Field

                  ↘

             Module → VectorSpace

```


| Structure | Requirements |

|-----------|--------------|

| Magma | Binary operation |

| Semigroup | Associativity |

| Monoid | + Identity |

| Group | + Inverses |

| AbelianGroup | + Commutativity |

| Ring | Addition (abelian group) + Multiplication (monoid) |

| Field | Ring with multiplicative inverses |


### 3.2 Graph Structures


```

Graph → DAG → Tree

      ↘ Planar

      ↘ Bipartite

      ↘ BoundedTreewidth(k)

      ↘ BoundedDegree(k)

```


### 3.3 Metric Structures


```

Metric → TriangleMetric → Euclidean

                       → Hyperbolic

                       → TreeMetric → Ultrametric

```


### 3.4 Order Structures


```

Poset → Lattice → CompleteLattice → BooleanAlgebra

                                  → HeytingAlgebra

```


---


## 4. Fingerprinting


Fast O(n) pre-filter to rule out impossible structure matches.


### Fingerprint Fields


```rust

pub struct StructureFingerprint {

    // Graph Invariants

    vertex_count: u32,

    edge_count: u32,

    max_degree: u32,

    has_cycles: bool,

    is_dag: bool,

    estimated_treewidth: u32,


    // Algebraic Properties

    has_associative_op: bool,

    has_commutative_op: bool,

    has_identity_element: bool,

    has_inverse_elements: bool,


    // Weisfeiler-Lehman Colors (k=3 iterations)

    wl_colors: [u32; 64],

}

```


### Compatibility Rules


| Structure | Quick Filter Rule |

|-----------|------------------|

| Tree | `!has_cycles && estimated_treewidth <= 1` |

| DAG | `!has_cycles \|\| is_dag` |

| Planar | `edge_count <= 3 * vertex_count - 6` |

| Monoid | `has_associative_op && has_identity_element` |

| Group | `has_associative_op && has_identity_element && has_inverse_elements` |

| BoundedTreewidth(k) | `estimated_treewidth <= k` |


### Confidence Scoring


```rust

fn confidence_for(&self, structure: StructureType) -> f64 {

    // 0.0 = definitely incompatible

    // 1.0 = definitely compatible

    // 0.5 = uncertain, needs deeper analysis

}

```


---


## 5. Distortion Analysis


Based on Minimum Description Length (MDL) principle.


### Core Metrics


**Compression Gain:**

```

Gain = Complexity(Original) / (Complexity(Embedded) + Complexity(Adapter))


- Gain > 1.0: Embedding is beneficial

- Gain ≈ 1.0: Neutral

- Gain < 1.0: Harmful

```


**Distortion Factor:**

```

Distortion = 1 / Gain


- Distortion = 1.0: Isomorphic (no loss)

- Distortion > 1.0: Some information loss

```


**Entropy Reduction (Thermodynamic):**

```

ΔS = log(original_complexity) - log(embedded_complexity)


- ΔS > 0: Entropy decreased (good optimization)

- ΔS < 0: Entropy increased (bad)

```


### Semantic Modes


```rust

pub enum SemanticMode {

    // Distortion MUST be 0. Default - no approximation allowed.

    Exact,


    // User has explicitly opted in to approximation.

    Approximate { max_distortion: f64 },

}

```


### Decision Rule


```rust

fn should_embed(gain: f64, mode: SemanticMode) -> bool {

    match mode {

        SemanticMode::Exact => gain >= 1.0,

        SemanticMode::Approximate { max_distortion } => {

            gain >= 1.0 / max_distortion

        }

    }

}

```


---


## 6. Structure Catalog


Registry of structures and their associated algorithms.


### Catalog Structure


```rust

pub struct StructureCatalog {

    structures: Vec<StructureType>,

    algorithms: HashMap<StructureType, Vec<AlgorithmEntry>>,

}


pub struct AlgorithmEntry {

    name: String,

    problem: String,        // "tsp", "shortest_path", "fold"

    complexity: ComplexityModel,

    description: String,

}

```


### Default Algorithms


| Structure | Problem | Algorithm | Complexity |

|-----------|---------|-----------|------------|

| Monoid | fold | binary_decomposition | O(log n) |

| Monoid | fold | parallel_reduction | O(log n) parallel |

| Tree | optimization | tree_dp | O(n) |

| Tree | lca | binary_lifting | O(log n) query |

| Tree | shortest_path | tree_distance | O(n) |

| Metric | tsp | christofides | O(n³), 1.5-approx |

| Euclidean | tsp | ptas | O(n² log n), (1+ε)-approx |

| TreeMetric | tsp | tree_tsp | O(n), exact |


### Complexity Models


```rust

pub enum ComplexityModel {

    Constant(f64),                           // O(1)

    Logarithmic { coefficient, overhead },   // O(log n)

    Linear { coefficient, overhead },        // O(n)

    Linearithmic { coefficient, overhead },  // O(n log n)

    Polynomial { exponent, coefficient, overhead }, // O(n^k)

    Exponential { base, coefficient },       // O(2^n)

}

```


---


## 7. Integration


### 7.1 With MAE (Meta-Algorithmic Engine)


MAE uses SRE for representation selection during optimization:


```rust

// In MAE pipeline

let fingerprint = extract_fingerprint(&pcg);

let matches = sre.find_compatible_structures(&fingerprint);


for m in matches {

    let algorithms = sre.catalog.algorithms_for(m.structure);

    let best = select_best_algorithm(algorithms, input_size);

    apply_transformation(pcg, m.structure, best);

}

```


### 7.2 With LoomLab (Discovery Engine)


LoomLab uses SRE for instance classification:


```rust

// In LoomLab explorer

let fp = fingerprint_instance(&tsp_instance);

let structure = classify_instance(&fp);


match structure {

    MetricStructure::Euclidean => apply_geometric_algorithms(),

    MetricStructure::TreeMetric => apply_tree_algorithms(),

    GraphStructure::BoundedTreewidth(k) => apply_dp(k),

    _ => apply_general_heuristics(),

}

```


### 7.3 The Probing Pipeline


```

Instance → Fingerprint → Candidates → Probes → Verified Structures

              < 1ms        instant     < 50ms      VF2++ if needed

```


---


## Implementation Status


### Complete ✅


- Structure type hierarchy (`structure_type.rs`)

- Fingerprint-based filtering (`fingerprint.rs`)

- Compression distortion metrics (`distortion.rs`)

- Algorithm catalog (`catalog.rs`)

- Main SRE interface (`mod.rs`)

- Constraint algebra (`constraint_algebra.rs`)

- Problem/structure graphs (`graph.rs`)


### In Progress ⏳


- Portfolio prober parallelization

- VF2++ integration for full isomorphism checking

- Hierarchical embedder (probes → kernels → exact)


### Planned 📋


- Metric embedders (Euclidean, tree, ultrametric)

- Dynamic structure learning

- Performance profiling database


--- 