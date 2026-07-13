// docs\specifications\06_optimization.md
## Navigation

**Previous:** [Runtime & Primitives](05_runtime_primitives.md)
**Next:** [Standard Library](07_stdlib.md)
**Up:** [README](README.md)

---

## Table of Contents

1. [Philosophy: Tactical vs Strategic](#1-philosophy-tactical-vs-strategic)
2. [Level 1: Tactical Optimizer](#2-level-1-tactical-optimizer)
3. [E-Graph Optimization](#3-e-graph-optimization)
4. [Meta-Algorithmic Engine (MAE)](#4-meta-algorithmic-engine-mae)
5. [Level 2: Strategic Optimizer](#5-level-2-strategic-optimizer)
6. [The Bootstrap Paradox](#6-the-bootstrap-paradox)
7. [Performance Characteristics](#7-performance-characteristics)

---

## 1. Philosophy: Tactical vs Strategic

Loom's optimization architecture follows a **two-level design** that separates fast, deterministic transformations from expensive, meta-algorithmic discovery.

**Core Design Principle:**
> Tactical optimizations (fast, local, always-on) provide baseline performance.
> Strategic optimizations (slow, global, opt-in) unlock maximum performance.

### Definitions

| Aspect | **Tactical** | **Strategic** |
|--------|-------------|---------------|
| Speed | Fast (<10ms overhead) | Slow (potentially minutes) |
| Scope | Local (per-function) | Global (whole-program) |
| Determinism | Deterministic | Heuristic |
| Activation | Always-on | Opt-in |
| Location | Integrated in `loomc` | Separate tool |

### Why Both Levels Matter

1. **Self-hosting:** Compiler can't depend on its own strategic optimizer during bootstrap
2. **User control:** Fast iteration (tactical) vs maximum performance (strategic)
3. **Architectural clarity:** Keeps compiler fast and optimizer powerful

---

## 2. Level 1: Tactical Optimizer

**Status:** ✅ IMPLEMENTED
**Activation:** Default (always-on)

### 2.1 Tail Call Optimization (TCO)

Converts recursive calls in **tail position** into loops.

**Implementation:** `src/pcg/phases/tco_detector.rs`

**Tail Recursive (optimized):**
```loom
fn{factorial, {n, acc},
  if{builtin_int_eq{n, 0},
    acc,
    factorial{builtin_int_sub{n, 1}, builtin_int_mul{acc, n}}}}
```

**Not Tail Recursive (stack grows):**
```loom
fn{factorial, {n},
  if{builtin_int_eq{n, 0},
    1,
    builtin_int_mul{n, factorial{builtin_int_sub{n, 1}}}}}
```

**Result:** `factorial(100000, 1)` completes instead of stack overflow.

### 2.2 Constant Folding

Evaluate operations at compile time when operands are constants.

```loom
// Before:
builtin_int_add{10, 20}

// After:
30
```

### 2.3 Dead Code Elimination

Remove code that is provably unreachable or unused.

```loom
// Before:
if{false, expensive_computation{x}, cheap_path{x}}

// After:
cheap_path{x}
```

### 2.4 Common Subexpression Elimination (CSE)

Identify and reuse expressions computed multiple times.

```loom
// Before:
let{a, builtin_int_add{x, y},
  let{b, builtin_int_add{x, y},  // Duplicate!
    builtin_int_mul{a, b}}}

// After:
let{a, builtin_int_add{x, y},
  builtin_int_mul{a, a}}
```

---

## 3. E-Graph Optimization

**Status:** ✅ IMPLEMENTED (Phase 19)

Loom uses **Greedoid-Guided Equality Saturation (GGES)** combining three structures:

| Structure | Domain | Purpose |
|-----------|--------|---------|
| **E-Graph** | Equivalences | Discover all equivalent programs |
| **Greedoid** | Sequences | Select optimal rewrite sequences |
| **Matroid** | Sets | Local optimizations |

### 3.1 The Three-Level Hierarchy

```
E-Graph (Equivalences)     ← Algebraic laws (unordered)
    │ guides
    ▼
Greedoid (Sequences)       ← Macro optimizations (ordered)
    │ contains
    ▼
Matroid (Sets)             ← Local optimizations (unordered)
```

### 3.2 LoomLang: E-Graph Language

Point-free categorical combinators:

```rust
define_language! {
    pub enum LoomLang {
        // Categorical (CCC)
        "id" = CatId,
        "compose" = CatCompose([Id; 2]),
        "fanout" = CatFanout([Id; 2]),
        "fst" = CatFst,
        "snd" = CatSnd,
        "curry" = CatCurry([Id; 1]),
        "uncurry" = CatUncurry([Id; 1]),
        "eval" = CatEval,

        // Primitives
        "add" = Add([Id; 2]),
        "mul" = Mul([Id; 2]),
        // ...

        // Higher-Order
        "map" = Map([Id; 2]),
        "fold" = Fold([Id; 3]),

        // Recursion Schemes
        "cata" = Cata([Id; 2]),
        "hylo" = Hylo([Id; 3]),
    }
}
```

### 3.3 Rewrite Rules

**Categorical Laws (Micro-Rewrites):**
```rust
rewrite!("id-left";  "(compose id ?f)" => "?f"),
rewrite!("uncurry-curry"; "(uncurry (curry ?f))" => "?f"),
rewrite!("fst-fanout"; "(compose fst (fanout ?f ?g))" => "?f"),
```

**Algebraic Simplification:**
```rust
rewrite!("add-zero"; "(add 0 ?x)" => "?x"),
rewrite!("mul-one"; "(mul 1 ?x)" => "?x"),
rewrite!("mul-2"; "(mul ?x 2)" => "(shl ?x 1)"),
```

**Functor Laws (Macro-Rewrites):**
```rust
rewrite!("functor-fusion";
    "(map ?f (map ?g ?xs))" => "(map (compose ?f ?g) ?xs)"),
```

### 3.4 Optimization Modes

```rust
pub enum EGraphMode {
    Fast { iterations: usize },      // JIT (<10ms)
    Thorough { node_limit: usize },  // AOT (full saturation)
    Greedoid { node_limit: usize },  // Macro-level choices
    Disabled,
}
```

### 3.5 CLI Interface

```bash
loom run program.loom                    # Default: Fast mode
loom build --optimize=thorough prog.loom # Full saturation
loom run --optimize=none program.loom    # No optimization
```

---

## 4. Meta-Algorithmic Engine (MAE)

**Status:** ✅ IMPLEMENTED (Phase 19+)
**Location:** `src/mae/`

MAE is the semantic reasoning layer that performs abductive optimization. It sits between user code and the base compiler, providing:

- **Structure-aware optimization**: Uses SRE to find compatible mathematical structures
- **Algorithm selection**: Chooses the best algorithm for detected structures
- **Safe transformation**: Clone-before-modify with automatic fallback

### 4.1 Architecture

```
┌─────────────────────────────────────────────────────────────────────┐
│  META-ALGORITHMIC ENGINE (MAE)                                      │
│  ├─ SessionGraph: L1 law verification cache                         │
│  ├─ Three-Layer Query Pattern: L1 → L2 → L3                         │
│  ├─ PatternClassifier: PCG → Category mapping                       │
│  ├─ GreedoidSolver: Overflow-aware transform selection              │
│  ├─ TransformRegistry: Name-based dispatch                          │
│  └─ EquivalentStructureFinder: Functorial path discovery            │
└─────────────────────────────────────────────────────────────────────┘
```

### 4.2 Pipeline Stages

1. **Feature Extraction**: PCG → StructureFingerprint
2. **Structure Detection**: SRE → Candidate Structures
3. **Representation Selection**: Best algorithm for detected structure
4. **Transformation**: E-graph rewrites guided by structure
5. **Verification**: Tiered verification (random → SMT → formal)
6. **Code Generation**: Optimized PCG output

### 4.3 Configuration

```rust
pub struct MAEConfig {
    /// Semantic mode (exact vs approximate)
    pub mode: SemanticMode,

    /// Maximum optimization time
    pub timeout: Duration,

    /// Minimum nodes before attempting optimization
    pub min_nodes_for_optimization: usize,

    /// Default estimated input size
    pub default_input_size: u64,
}
```

### 4.4 Key Invariant: Safe Fallback

```rust
// MANDATORY: Clone-before-modify ensures safe fallback
let original = pcg.clone();

let result = std::panic::catch_unwind(|| {
    self.optimize_inner(pcg, &start)
});

match result {
    Ok(Ok(optimized)) => Ok(optimized),
    Ok(Err(_)) | Err(_) => Ok(original), // Safe fallback
}
```

### 4.5 Implementation Files

| File | Lines | Purpose |
|------|-------|---------|
| `src/mae/mod.rs` | 61 | Module exports |
| `src/mae/pipeline.rs` | 477 | Full optimization pipeline |
| `src/mae/session_graph.rs` | ~300 | Law verification cache |
| `src/mae/representation_selector.rs` | ~350 | SRE-based algorithm selection |
| `src/mae/tiered_verifier.rs` | ~250 | Multi-tier verification |
| `src/mae/pcg_extractor.rs` | ~200 | PCG feature extraction |
| `src/mae/greedoid.rs` | ~400 | Transform selection |
| `src/mae/esf.rs` | ~350 | Equivalent Structure Finder |
| `src/mae/classifier.rs` | ~200 | Pattern classification |
| `src/mae/transforms.rs` | ~300 | Transform registry |
| `src/mae/codegen.rs` | ~250 | Code generation |
| `src/mae/semantic_patterns.rs` | ~200 | Semantic pattern detection |

**Total:** ~4,100 lines

### 4.6 Integration with SRE

MAE uses SRE (see [09: SRE](09_sre.md)) for structure detection:

```rust
// Find best representation
let best = selector.select_best(&pcg, "optimization", input_size);

// Apply structure-specific optimization
match best.structure {
    StructureType::Algebraic(AlgebraicStructure::Monoid) => {
        // Use greedoid-guided extraction for fold fusion
        EGraphMode::Greedoid { ... }
    }
    StructureType::Graph(GraphStructure::Tree) => {
        // Enable tree-specific DP optimizations
        EGraphMode::Greedoid { ... }
    }
    _ => EGraphMode::Fast { iterations: 20 }
}
```

---

## 5. Level 2: Strategic Optimizer

**Status:** ⏳ IN PROGRESS
**Activation:** `loom-optimize --profile=aggressive myfile.loom`

### Overview

Separate preprocessing tool for expensive whole-program analysis.

```
User writes: naive.loom
    ↓
[OPTIONAL] loom-optimize naive.loom → optimized.loom
    ↓
loomc compile optimized.loom → fast executable
```

### Capabilities (When Complete)

**Algorithm Discovery:**
```loom
// Input: Bubble sort O(n²)
// Output: Merge sort O(n log n)
```

**Law-Based Rewriting:**
```loom
// Input:
map{f, map{g, list}}

// Output (Functor composition):
map{compose{f, g}, list}
```

### Matroid-Based Transform Selection

Uses Matroid theory to select compatible transformations:

```rust
fn select_transforms(candidates: Vec<Transform>) -> Vec<Transform> {
    let matroid = Matroid::from_compatibility_matrix(&candidates);
    let selected = matroid.find_max_independent_set();
    topological_sort(selected)
}
```

---

## 6. The Bootstrap Paradox

### The Problem

If Pathfinder is written in Pure Loom, how do we compile it?

### The Solution: Three-Stage Bootstrap

**Stage 0:** Write `pathfinder_v0.loom` (hand-optimized)

**Stage 1:** Use pathfinder_v0 to optimize pathfinder_v1

**Stage 2:** Verify fixed point (v1 output == v2 output)

**Key:** Tactical optimization (Level 1) is sufficient to bootstrap. The compiler compiles Pathfinder with TCO, constant folding, DCE - no chicken-and-egg.

---

## 7. Performance Characteristics

### Compilation Overhead

| Level | Overhead | 1000 LOC Program |
|-------|----------|------------------|
| Level 0 (None) | 0ms | 5ms |
| Level 1 (Tactical) | +5-10ms | 15ms |
| E-Graph (Fast) | +10ms | 25ms |
| Level 2 (Strategic) | +30s-5min | Varies |

### Runtime Performance

| Optimization | Average Speedup |
|--------------|-----------------|
| TCO | 1.5x (prevents crash) |
| Constant Folding | 1.1x |
| DCE | 1.2x |
| CSE | 1.15x |
| E-Graph | 1.3x |
| **Combined** | **2.0-3.0x** |

### Binary Size

| Optimization | Size Change |
|--------------|-------------|
| DCE | -30% to -50% |
| Constant Folding | -5% to -10% |
| CSE | -2% to -5% |
| **Combined** | **-35% to -60%** |

---

## Implementation Status

### Level 1 (Tactical) - ✅ COMPLETE

- `src/pcg/phases/tco_detector.rs` - TCO detection
- `src/compiler/optimizer/level1.rs` - Constant folding, DCE
- `src/compiler/optimizer/cse.rs` - Common subexpression elimination

### E-Graph (Phase 19) - ✅ COMPLETE

- `src/egraph/language.rs` - LoomLang definition
- `src/egraph/rules/*.rs` - Categorical, algebraic, fusion rules
- `src/egraph/optimizer.rs` - EGraphOptimizer
- `src/egraph/greedoid.rs` - Greedoid-guided extraction
- `src/egraph/law_compiler/` - Law → Rule compiler

### MAE (Phase 19+) - ✅ COMPLETE

- `src/mae/pipeline.rs` - Full optimization pipeline with fallback
- `src/mae/representation_selector.rs` - SRE-based algorithm selection
- `src/mae/tiered_verifier.rs` - Multi-tier verification
- `src/mae/session_graph.rs` - Law verification cache
- `src/mae/greedoid.rs` - Overflow-aware transform selection
- `src/mae/esf.rs` - Equivalent Structure Finder
- `src/mae/pcg_extractor.rs` - Feature extraction
- `src/mae/classifier.rs` - Pattern classification

### Level 2 (Strategic) - ⏳ IN PROGRESS

- ✅ ESF infrastructure
- ⏳ Categorical API
- ⏳ Law database integration
- ⏳ Self-hosting Pathfinder

---
j