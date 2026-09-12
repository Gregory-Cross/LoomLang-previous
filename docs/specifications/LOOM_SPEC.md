// docs\specifications\LOOM_SPEC.md
## How to Read This Document

This is the **single canonical specification** for the Loom programming language and LoomLab discovery engine. It consolidates 12+ numbered specs and recent Phase documents into one LLM-optimized reference.

**Structure:**
- **Part 1:** Philosophy - Why Loom exists, the Anti-Type Manifesto
- **Part 2:** Language - Syntax, semantics, core constructs
- **Part 3:** Compilation - Two-graph architecture, pipeline phases
- **Part 4:** Advanced Systems - LoomLab, SRE, Void Layer
- **Appendices:** Tooling, glossary, references

---

# PART 1: PHILOSOPHY & FOUNDATIONS

## 1.1 The Anti-Type Manifesto

**Core Thesis:** Type Theory is junk mathematics—valid but miscast. It's a catch-all non-concept that conflates orthogonal concerns.

### What Types Actually Are (Multiple Orthogonal Concepts)

| What "Type" Usually Means | What It Actually Is | Loom's Approach |
|---------------------------|---------------------|-----------------|
| "Int is a type" | A **carrier** (value space) | `carrier{Int}` |
| "List<T> is a type" | A **structure** (carrier + operations + laws) | `struc{List, ...}` |
| "Functor is a type class" | A **contract** (law requirements) | `contract{Functor, ...}` |
| "a → b is a function type" | A **relation** (subset of A × B) | `fn{...}` defines a relation |
| "T is a polymorphic type" | Monomorphization at compile time | Concrete instances only in graphs |

### The Two Foundations

Loom is built on exactly **two primitive concepts**:

1. **Structure** = Carriers + Relations + Laws
   - A thing with internal organization
   - Examples: Group, List, Graph, TSPInstance

2. **Relation** = Subset of A × B
   - A connection between things
   - Operations, functions, morphisms, functors = specialized relations

**Everything else derives from these two foundations.**

### Why This Matters

```
Traditional Type System:
  "List<Int> : Type"          -- What does this even mean?
  "List : Type → Type"        -- Higher-kinded? Generic? Functor?
  "Functor[List] : Instance"  -- Now mixing levels...

Loom Structural Approach:
  carrier{Int}                -- Value space: integers
  struc{List, carrier{A}, {   -- Structure with one carrier parameter
    Nil{},                    -- Constructor: empty list
    Cons{A, List(A)}          -- Constructor: prepend element
  }}
  impl{Functor, List, {...}}  -- List implements Functor contract
```

The type-theoretic version conflates carrier membership, structure definition, and contract satisfaction into one confused "type" concept. Loom keeps them separate.

### What This Enables

1. **MasterGraph contains pure math** - No "generic types" or placeholders
2. **PSG contains program structure** - No math theorems
3. **Clean compilation** - Each phase has clear input/output
4. **Provable optimization** - Laws enable verified transforms

---

## 1.2 The Two Foundations: Structure & Relation

### Structure

A **Structure** consists of:
- **Carriers**: Value spaces (the "stuff" the structure contains)
- **Relations**: Operations, functions, morphisms
- **Laws**: Equations that relations must satisfy

```loom
struc{Monoid, carrier{M}, {
  // Relations (operations)
  empty{} -> M,
  combine{M, M} -> M,

  // Laws (constraints on relations)
  law{left_identity, {x},
    eq{combine{empty{}, x}, x}},
  law{right_identity, {x},
    eq{combine{x, empty{}}, x}},
  law{associativity, {x, y, z},
    eq{combine{combine{x, y}, z}, combine{x, combine{y, z}}}}
}}
```

### Relation

A **Relation** is a subset of A × B. It connects elements of one structure to elements of another (or the same) structure.

**Key insight:** Functions are just deterministic relations. Morphisms are just structure-preserving relations.

```loom
// A relation: pairs (x, y) where x² + y² < 1
relation{InsideUnitCircle, Int, Int,
  fn{x, y, lt{add{mul{x, x}, mul{y, y}}, 1}}}

// A function is a right-unique relation (each input maps to exactly one output)
fn{square, {x}, mul{x, x}}

// A morphism is a relation that preserves structure
morphism{ListToOption, List, Option,
  fn{list, if{is_empty{list}, None{}, Some{head{list}}}}}
```

---

## 1.3 Mathematical Primitives

### Numeric Carriers

These are the only non-structure primitives:

| Carrier | Symbol | Description |
|---------|--------|-------------|
| Natural numbers | ℕ | 0, 1, 2, ... |
| Integers | ℤ | ..., -2, -1, 0, 1, 2, ... |
| Rationals | ℚ | p/q where p, q ∈ ℤ |
| Reals | ℝ | Continuous values |

### Structural Primitives

Everything else is a structure:

```loom
// Boolean: structure with two elements and operations
struc{Bool, {
  True{},
  False{},
  and{Bool, Bool} -> Bool,
  or{Bool, Bool} -> Bool,
  not{Bool} -> Bool
}}

// Unit: structure with exactly one element
struc{Unit, {
  Unit{}
}}

// Pair: product structure
struc{Pair, carrier{A}, carrier{B}, {
  Pair{A, B},
  fst{Pair(A, B)} -> A,
  snd{Pair(A, B)} -> B
}}
```

---

## 1.4 Categorical Foundations (from Void Layer)

### Free Monoidal Categories

The Void Layer provides the categorical skeleton for LoomLab's morphism enumeration:

- **Objects**: Signatures (input/output carrier configurations)
- **Morphisms**: Algorithms (structure-preserving transformations)
- **Tensor**: Parallel composition
- **Composition**: Sequential composition

```loom
// Signature: describes carrier configurations
signature{TSPState, {
  PartialTour,      -- Current tour (can be incomplete)
  UnvisitedSet,     -- Cities not yet visited
  CostSoFar         -- Running total
}}

// Morphism: algorithm as categorical arrow
morphism{Greedy2Opt,
  source{TSPState},
  target{TSPState},
  // Implementation: extend tour, apply 2-opt improvement
  ...
}
```

### The Morphism Pool

LoomLab maintains a pool of morphisms indexed by signature. New algorithms are discovered by:
1. **Composition**: Chain existing morphisms
2. **Tensor**: Run morphisms in parallel
3. **Feedback**: Loop morphisms with state threading

---

# PART 2: LANGUAGE

## 2.1 Syntax: Atoms & Structures

### The Atom Pattern

Everything in Loom is an **Atom** with a name and optional arguments:

```
Name{}              -- Nullary atom
Name{arg}           -- Unary atom
Name{arg1, arg2}    -- Binary atom
Name{arg1, ..., argN}  -- N-ary atom
```

**Key principle:** Curly braces `{}` are the ONLY delimiter. No parentheses for calls, no square brackets for arrays.

### Examples

```loom
// Nullary
True{}
None{}
Unit{}

// Unary
Some{42}
Cons{5, Nil{}}

// Binary
Pair{1, 2}
add{x, y}

// Nested
Cons{1, Cons{2, Cons{3, Nil{}}}}
```

### Functions

```loom
fn{name, {param1, param2}, body}

// Example: factorial
fn{factorial, {n},
  if{eq{n, 0},
    1,
    mul{n, factorial{sub{n, 1}}}}}
```

### Let Bindings

```loom
let{name, value, body}

// Example
let{x, add{1, 2},
  mul{x, x}}  // Result: 9
```

### Pattern Matching

```loom
match{expr,
  case{Pattern1, result1},
  case{Pattern2, result2},
  case{_, default}}

// Example: list head with default
fn{head_or_default, {list, default},
  match{list,
    case{Nil{}, default},
    case{Cons{h, _}, h}}}
```

### Conditionals

```loom
if{condition, then_branch, else_branch}

// Example
fn{abs, {x},
  if{lt{x, 0}, neg{x}, x}}
```

---

## 2.2 Structures, Contracts, Implementations

### Structure Definition

```loom
struc{StructureName, carrier{A}, carrier{B}, {
  // Constructors
  Constructor1{...},
  Constructor2{...},

  // Operations
  operation{...} -> ResultCarrier,

  // Laws
  law{law_name, {params}, equation}
}}
```

### Contract Definition

A contract specifies laws that implementations must satisfy:

```loom
contract{Functor, carrier{F}, {
  fn{map, {f, fa}, ...},

  law{identity, {x},
    eq{map{id, x}, x}},

  law{composition, {f, g, x},
    eq{map{compose{f, g}, x}, map{f, map{g, x}}}}
}}
```

### Implementation

```loom
impl{Functor, List, {
  fn{map, {f, list},
    match{list,
      case{Nil{}, Nil{}},
      case{Cons{h, t}, Cons{f{h}, map{f, t}}}}}
}}
```

---

## 2.3 Tail Call Optimization (TCO)

### Direct Recursion

```loom
// TCO: accumulator pattern
fn{sum_list, {list, acc},
  match{list,
    case{Nil{}, acc},
    case{Cons{h, t}, sum_list{t, add{acc, h}}}}}  // Tail call

// Entry point
fn{sum, {list}, sum_list{list, 0}}
```

### Mutual Recursion (Planned)

```loom
// Even/odd with TCO
fn{is_even, {n},
  if{eq{n, 0}, True{}, is_odd{sub{n, 1}}}}

fn{is_odd, {n},
  if{eq{n, 0}, False{}, is_even{sub{n, 1}}}}
```

---

## 2.4 Module System

### Imports

```loom
import{stdlib/carriers/option}
import{stdlib/implementations/list}

fn{main, {},
  let{x, Some{42},
    map{print, x}}}
```

### Resolution Order

1. Project root: `./path/to/module.loom`
2. Standard library: `stdlib/path/to/module.loom`
3. Installed packages: `~/.loom/packages/...`

---

# PART 3: COMPILATION

## 3.1 The Two-Graph Architecture

Loom uses two complementary graphs:

### MasterGraph (Mathematical Structure Database)

**Contains:** Pure mathematical structures from Lean mathlib
**Purpose:** Laws, theorems, structure definitions, proven properties

```
┌─────────────────────────────────────────────┐
│              MasterGraph                     │
├─────────────────────────────────────────────┤
│ Structures: Monoid, Group, Ring, Field...   │
│ Carriers: Int, Nat, Real, List, Option...   │
│ Laws: associativity, commutativity, etc.    │
│ Theorems: Proven properties from mathlib    │
└─────────────────────────────────────────────┘
```

**Rules:**
- ✅ Structure definitions, concrete instances
- ❌ Layout, implementation details, generics, placeholders

### Program Structure Graph (PSG)

**Contains:** User's program structure
**Purpose:** Track what the user defined and how it relates to MasterGraph

```
┌─────────────────────────────────────────────┐
│                   PSG                        │
├─────────────────────────────────────────────┤
│ User structures: MyList, Config, etc.       │
│ User functions: main, process, transform... │
│ User impls: impl{Functor, MyList, ...}      │
│ Binding info: What names resolve to what    │
└─────────────────────────────────────────────┘
```

### PCG (Program Constraint Graph)

**Contains:** Intermediate compilation state
**Purpose:** AST after parsing, before graph extraction

---

## 3.2 Seven-Phase Pipeline

```
Source Code
    ↓
[Phase 1: Parse] → PCG (raw AST)
    ↓
[Phase 2: Bind] → PCG with resolved names
    ↓
[Phase 3: Extract] → PSG (program structure)
    ↓
[Phase 4: TCO] → PSG with tail calls marked
    ↓
[Phase 5: Mono] → Monomorphized PSG (no generics)
    ↓
[Phase 6: Codegen] → Cranelift IR
    ↓
[Phase 7: Link] → Executable / JIT
```

### Phase 1: Parsing

- Input: Source text
- Output: PCG (AST nodes with spans)
- Tool: Loom parser (hand-written recursive descent)

### Phase 2: Binding

- Input: PCG
- Output: PCG with resolved names
- Resolves: Variable references, import resolution, scope analysis

### Phase 3: PSG Extraction

- Input: Bound PCG
- Output: PSG
- Extracts: Structure definitions, function graphs, impl blocks

### Phase 4: TCO Detection

- Input: PSG
- Output: PSG with tail calls marked
- Detects: Direct tail recursion, accumulator patterns

### Phase 5: Monomorphization

- Input: PSG with generics
- Output: Concrete PSG (all generic instances materialized)
- Example: `map<Int>`, `map<String>` become separate functions

### Phase 6: Code Generation

- Input: Monomorphized PSG
- Output: Cranelift IR
- Backend: Cranelift (JIT and AOT)

### Phase 7: Linking

- Input: Cranelift IR
- Output: Executable or JIT-compiled function
- Options: `loom run` (JIT), `loom build` (AOT)

---

## 3.3 Optimization Levels

### Tactical (Level 1) - Always On

Fast, safe optimizations that don't require deep analysis:

| Optimization | Description |
|--------------|-------------|
| TCO | Tail calls become loops |
| Inlining | Small functions inlined |
| Constant folding | `add{1, 2}` → `3` |
| Dead code elimination | Remove unreachable code |

### Strategic (Level 2) - E-Graph Optimization

Law-based rewriting using E-Graph:

```loom
// E-Graph discovers: map{f, map{g, xs}} = map{compose{f, g}, xs}
// Rewrites nested maps to single pass
```

### LoomLab Discovery - Meta-Algorithmic

Not an optimization "level" but a separate system:
- Discovers new algorithms
- Uses CEGIS (CounterExample-Guided Inductive Synthesis)
- Writes algorithms in Loom, not Rust

---

# PART 4: ADVANCED SYSTEMS

## 4.1 Standard Library Structure

```
stdlib/
├── carriers/          -- Basic carrier definitions
│   ├── int.loom
│   ├── bool.loom
│   ├── option.loom
│   └── result.loom
├── contracts/         -- Mathematical contracts
│   ├── functor.loom
│   ├── monad.loom
│   └── monoid.loom
├── implementations/   -- Contract implementations
│   ├── list.loom
│   └── option_impl.loom
└── loomlab/           -- LoomLab discovery components
    ├── matroid.loom
    ├── hypothesis.loom
    └── controller.loom
```

---

## 4.2 SRE: Structural Representation Engine

The SRE detects mathematical structure in user programs:

### Structure Detection Pipeline

```
User Program → Fingerprint → Match MasterGraph → Suggest Laws
```

### Fingerprinting

```loom
// User writes:
fn{my_combine, {a, b}, ...}

// SRE detects:
// - Binary operation
// - Appears associative in tests
// - Has identity element
// → Suggests: Monoid structure
```

### Distortion Analysis

Measures how "close" a user structure is to a known mathematical structure:

```
Distortion = 0: Perfect match (is a Monoid)
Distortion < 0.1: Almost a Monoid (one edge case fails)
Distortion > 0.5: Not really a Monoid
```

---

## 4.3 LoomLab: The Discovery Engine

LoomLab is Loom's meta-algorithmic discovery system. It replaces the old "Pathfinder" concept.

### Five-Role Hierarchy

| Role | Responsibility | Analogy |
|------|---------------|---------|
| **Orchestrator** | Strategic decisions, mode switching | CEO |
| **Controller** | Execute solving loops, propagation | Worker |
| **Scientist** | Learn from conflicts, update trust | Theorist |
| **Architect** | Compile strategies into executable form | Tool Builder |
| **Critic** | Verify solutions, audit claims | Auditor |

### The ViewCoordinator (Phase 50)

Synchronizes four structural representations:

```
┌───────────────────────────────────────────────┐
│              ViewCoordinator                   │
├───────────────────────────────────────────────┤
│  Lattice ◄──► Permutation ◄──► Matroid ◄──► Braid │
│  (Edge)      (Cycle)         (Forest)    (Trace) │
└───────────────────────────────────────────────┘
```

- **Lattice View**: Edge inclusion/exclusion with proof strength
- **Permutation View**: Tour as permutation in S_n
- **Matroid View**: Spanning tree structure
- **Braid View**: Search trace with equivalence (Artin relations)

### Exsolvent Number System (Phase 54)

Exact arithmetic using Gosper Continued Fractions:

```loom
struc{Exsolvent, {
  Terms(Stream(Integer))  -- Lazy CF stream [0; a₁, a₂, ...]
}}

// Benefits:
// - No floating-point truncation
// - Exact belief arithmetic
// - Obstruction relations preserved
```

### Algebraic Invariant Engine (Phase 32)

Static analysis tools beneath the topological deck:

- **Stanley-Reisner Bridge**: Simplicial complex → polynomial ring
- **Cohen-Macaulay Detection**: Is divide-and-conquer safe?
- **Koszul Transform**: O(n) cohomology for quadratic problems
- **Derived Morita Equivalence**: Hash algorithms by categorical structure

### Universal Algebraic Engine (Phase 31-33)

Domain-agnostic optimization via `OptimizationDomain` trait:

```rust
pub trait OptimizationDomain {
    type Element;       // Edge, Literal, Assignment, ...
    type Constraint;    // TSPConstraint, Clause, ...
    type Solution;      // Tour, Assignment, ...

    fn propagate(&self, state: &EdgeState) -> PropagationResult;
    fn analyze_conflict(&self, state: &EdgeState) -> ConflictClause;
}
```

**Three-State Model**: Elements are Selected, Unselected, or Removed.
**CDCL Integration**: Conflict-Driven Clause Learning adapted from SAT.
**Syzygy-CDCL Bridge**: Conflict clauses = first syzygies of constraint ideal.

### Algebraic Engines (Phase 31-32)

Three specialized engines:

1. **Tropical Engine**: min-plus semiring for cost barrier detection
2. **Cluster Engine**: Fomin-Zelevinsky mutations for structured evolution
3. **Spectral Engine**: Mayer-Vietoris for topological parallelism

### Structural Induction (Phase 54)

Well-founded orders for recursive reasoning:

```loom
contract Inductive(A : Carrier) {
    relation less_than : A -> A -> Bool
    fn is_base : A -> Bool
    fn decompose : A -> List(A)

    law well_founded: forall chain. is_descending(chain) => is_finite(chain)
}
```

### Galois-Braid Formalism (Phase 35)

- **Strategy = Galois morphism**: α (abstract), γ (concretize)
- **History = Braid**: Search traces with Artin relations
- **Invariants**: Enable deduplication and transfer learning

---

## 4.4 Void Layer: Categorical Morphism Enumeration

The Void Layer provides the categorical skeleton for algorithm discovery:

### Morphism Pool

A pool of morphisms indexed by (Domain, Codomain) signatures:

```loom
pool{TSPMorphisms,
  // Constructive morphisms
  Greedy{}: Empty → PartialTour,
  Extend{}: PartialTour × City → PartialTour,

  // Improvement morphisms
  TwoOpt{}: Tour → Tour,
  OrOpt{}: Tour → Tour,

  // Composition
  GreedyTwoOpt = compose{Greedy, TwoOpt}
}
```

### Enumeration Strategy

1. Enumerate by **complexity** (simple morphisms first)
2. **Compose** to create new morphisms
3. **Test** against oracle (best-known solution)
4. **Prune** by derived equivalence

---

## 4.5 Compositional Hypothesis Engine (Phase 12)

ECS-based architecture for hypothesis management:

### Entity-Component-System

- **Entities**: Hypotheses (conjectured laws, algorithms)
- **Components**: Evidence, confidence, test results
- **Systems**: Verification, ranking, pruning

### Ledger System

Tracks hypothesis lifecycle:
- **Birth**: New hypothesis created
- **Growth**: Evidence accumulates
- **Death**: Hypothesis refuted or superseded

---

# APPENDICES

## Appendix A: Tooling Reference

### CLI Commands

| Command | Description |
|---------|-------------|
| `loom run main.loom` | Compile and execute via JIT |
| `loom build main.loom -o prog` | Compile to executable |
| `loom build --release` | Aggressive optimizations |

### Debug Flags

| Flag | Description |
|------|-------------|
| `--dump-pcg` | Print PCG after parsing |
| `--dump-psg` | Print PSG after extraction |
| `--trace-binding` | Show name resolution |
| `--trace-mono` | Show monomorphization |

---

## Appendix B: Glossary

| Term | Definition |
|------|------------|
| **Carrier** | A value space (like Int, Bool). NOT a "type". |
| **Structure** | Carriers + Relations + Laws |
| **Relation** | Subset of A × B |
| **Contract** | Laws that implementations must satisfy |
| **Implementation** | Concrete realization of a contract |
| **PCG** | Program Constraint Graph (AST) |
| **PSG** | Program Structure Graph (extracted structure) |
| **MasterGraph** | Mathematical structure database |
| **LoomLab** | Meta-algorithmic discovery engine |
| **SRE** | Structural Representation Engine |
| **Void Layer** | Categorical morphism enumeration |
| **Exsolvent** | Exact arithmetic via continued fractions |
| **OptimizationDomain** | Trait for domain-agnostic optimization |
| **Three-State Model** | Selected/Unselected/Removed for partial solutions |
| **CDCL** | Conflict-Driven Clause Learning |
| **Syzygy** | Algebraic relation among constraints |
| **Galois Connection** | Abstract/Concrete duality for strategies |
| **Braid Group** | Search trace equivalence structure |
| **Tropical Semiring** | (min, +) algebra for cost analysis |
| **Cluster Algebra** | Fomin-Zelevinsky mutation system |

---

## Appendix C: Dead Terminology (Do Not Use)

| Dead Term | Replacement |
|-----------|-------------|
| "Pathfinder" | LoomLab |
| "Level 1/2 Strategist" | Controller/Scientist |
| "Type" (for Loom concepts) | Carrier, Structure, or Relation |
| "Type System" | Structural System |
| "SemanticNavigator" | Unified Evaluator |
| "Tabula Rasa" | Oracle-Guided Universal Engine |

---

## Appendix D: File Locations

### Specifications

```
docs/specifications/
├── 01_introduction.md        -- Getting started
├── 02_core_semantics.md      -- Syntax, TCO
├── 03_structure_relation.md  -- Two Foundations
├── 04_compilation_pipeline.md -- Two-graph, phases
├── 05_runtime_primitives.md  -- Micro-kernel runtime
├── 06_optimization.md        -- Tactical, Strategic
├── 07_stdlib.md              -- Standard library
├── 08_tooling_reference.md   -- CLI, modules
├── 09_sre.md                 -- Structure detection
├── 10_loomlab.md             -- Discovery engine
├── 11_void_layer.md          -- Categorical enumeration
├── 12_compositional_hypothesis_engine.md -- ECS
└── LOOM_SPEC.md              -- THIS FILE (consolidated)
```

### Source Code

```
src/
├── parser.rs                 -- Hand-written parser
├── pcg/                      -- PCG types and phases
├── psg/                      -- PSG extraction
├── codegen/                  -- Cranelift backend
├── egraph/                   -- E-Graph optimizer
├── sre/                      -- Structure detection
└── loomlab/                  -- Discovery engine

stdlib/
├── carriers/                 -- Basic carriers
├── contracts/                -- Functor, Monad, etc.
├── implementations/          -- List, Option, etc.
└── loomlab/                  -- LoomLab in Loom
```

---

## Appendix E: References

### Core Concepts

- **Category Theory**: Mac Lane, "Categories for the Working Mathematician"
- **Continued Fractions**: Gosper, "Continued Fraction Arithmetic" (HAKMEM 101)
- **Greedoid Theory**: Korte et al., "Greedoids"

### Internal Documents

- `docs/BERTRAM_CONTEXT_PACKAGE.md` - Mathematical context
- `docs/specifications/PHASE_50_GRAND_SYNTHESIS.md` - ViewCoordinator
- `docs/specifications/PHASE_54_EXSOLVENT_CALCULUS.md` - Exact arithmetic

// docs\specifications\01_introduction.md
---

## 1. What is Loom?

Loom is a **self-hosting, proof-carrying, meta-algorithmically optimizing** functional programming language designed to bridge the gap between mathematical rigor and practical software engineering.

**In One Sentence:**
> Loom is OCaml meets Lean - a language where programs carry mathematical proofs of correctness, and the compiler uses category theory to discover optimal algorithms automatically.

### 1.1 Project Philosophy

**"Mathematics meets Engineering"**

Loom aims to prove that:
1. **Rigor doesn't require sacrifice** - Proofs can coexist with performance
2. **Optimization can be automated** - Meta-algorithms can discover better implementations
3. **Self-hosting is achievable** - A compiler can compile itself while carrying proofs

**Core Values:**
- **Correctness:** Programs prove they work (via MasterGraph laws)
- **Performance:** Meta-algorithmic optimization finds fastest implementations
- **Pragmatism:** Baseline compilation is fast (<10ms for small programs)
- **Transparency:** Two-level optimization makes trade-offs explicit

---

## 2. Core Design Principles

### 2.1 The Two-Graph Knowledge System

Loom's architecture separates **encyclopedic knowledge** (mathematics) from **ephemeral knowledge** (user programs):

```
┌─────────────────────────────────────────────────────────────┐
│ MASTERGRAPH (Encyclopedic - Shared, Immutable)             │
│ • Built from Lean mathlib (~40,000 theorems)               │
│ • Defines: Int, List, Functor, Monad, category theory      │
│ • Stores: Laws, proofs, carrier/contract definitions       │
│ • Built once, loaded in <10ms                              │
└─────────────────────────────────────────────────────────────┘
                           ↕ Lazy Handshake
┌─────────────────────────────────────────────────────────────┐
│ PSG (Per-Program - Ephemeral, User-Specific)               │
│ • Built from user's .loom files                            │
│ • Defines: User structures, implementations, functions     │
│ • References MasterGraph laws by ID (no duplication)       │
│ • Rebuilt on every compilation                             │
└─────────────────────────────────────────────────────────────┘
```

**Why This Matters:**
- Fast incremental compilation (only rebuild PSG, reuse MasterGraph)
- Encyclopedic law library without per-compilation overhead
- Clear separation: "what mathematics knows" vs "what this program defines"

### 2.2 Tactical vs Strategic Optimization

Loom has a **two-level optimization philosophy**:

| Aspect | **Tactical** (Level 1) | **Strategic** (Level 2) |
|--------|------------------------|-------------------------|
| Speed | Fast (<10ms overhead) | Slow (potentially minutes) |
| Scope | Local (per-function) | Global (whole-program) |
| Determinism | Deterministic | Heuristic |
| Activation | Always-on | Opt-in |
| Examples | TCO, constant folding, DCE | Algorithm discovery, pattern rewriting |

```
User writes: naive.loom (straightforward but slow)
    ↓
[OPTIONAL] loom-optimize naive.loom → optimized.loom
    ↓
loomc compile optimized.loom → fast executable
```

### 2.3 Self-Hosting with Bootstrap Honesty

**Goal (Phase 17):** The Loom compiler (`loomc`) will be written in Pure Loom and compile itself.

**Bootstrap Paradox:** LoomLab (the discovery engine) cannot discover algorithms for its own implementation during compilation.

**Solution:** LoomLab's core is written in Rust with FFI bridges. Discovery logic migrates to Loom incrementally as the Loomifier converts ripe code. See `10_loomlab.md` for current architecture.

### 2.4 Proof-Carrying Code

Loom programs don't just "work" - they **prove** they work:

```loom
impl{Functor, MyContainer, {
  fn{map, {f, container}, ...},

  proof{functor_identity,
    // Prove: map(id, x) = x
    ...},

  proof{functor_composition,
    // Prove: map(f∘g, x) = map(f, map(g, x))
    ...}
}}
```

The compiler **verifies** these proofs against MasterGraph's axioms. If proof fails, compilation fails.

---

## 3. Language Syntax

### 3.1 The Structural Calculus

Loom has only two syntactic constructs:

```rust
enum SyntaxElement {
    Atom(String),           // Identifiers, literals, symbols
    Structure {
        head: SyntaxElement,
        body: Vec<SyntaxElement>,
        container: ContainerType,
    }
}
```

This minimal syntax enables maximum expressiveness through composition.

**Key Principle:** The parser is intentionally "dumb" - it recognizes only atoms and structures, deferring all semantic analysis to later phases.

### 3.2 Container Semantics

Containers define how their contents are interpreted:

| Container | Semantic Intent | Example |
|-----------|-----------------|---------|
| `()` | Application/Evaluation | `f(x, y)` |
| `{}` | Definition/Construction | `struc{Name, ...}` |
| `[]` | Collection/Sequencing | `[1, 2, 3]` |
| `<>` | Abstraction/Parametrization | `List<A>` |

**Examples:**

```loom
// Function application uses ()
map(f, list)

// Structure definition uses {}
struc{Point, {x: Int, y: Int}}

// Collections use []
[1, 2, 3, 4, 5]

// Value space parameters use <>
Option<String>
```

### 3.3 Universal Prefix Notation

All operations use prefix notation for uniformity:

```loom
// Arithmetic
+(1, 2)           // Not: 1 + 2
*(3, +(4, 5))     // Not: 3 * (4 + 5)

// Comparison
>(x, 0)           // Not: x > 0
==(a, b)          // Not: a == b

// Function application
map(f, list)      // Apply f to each element
compose(f, g)     // Function composition
```

### 3.4 The "Dumb Parser" Design Principle

The lexer and parser are intentionally kept minimal:

- **Lexer:** Recognizes only `Atom` and structural delimiters. No special tokens for operators.
- **Parser:** Constructs `PCGNode::Atom` and `PCGNode::Structure` only. No semantic knowledge.

This means:
- `==` is parsed as `Token::Atom("==")`, not `Token::EqualEqual`
- `>=(x, y)` becomes `Structure { head: Atom(">="), body: [Atom("x"), Atom("y")] }`

**Why This Matters:**
1. **Simplicity:** Parser stays under 300 LOC
2. **Extensibility:** Users can define new operators without modifying the compiler
3. **Uniformity:** All operations follow the same syntactic rules
4. **Separation:** Semantic knowledge lives in `BindingResolver` and `CodeGen`

---

## 4. Numeric and String Literals

### 4.1 Numeric Literals

Loom supports both decimal and hexadecimal notation:

```loom
// Decimal
255
42
123/456           // Rational

// Hexadecimal (0x prefix)
0xFF              // 255
0x2A              // 42
0x7B/0x1C8        // 123/456 as rational

// Real numbers (continued fraction notation)
real{0x3, [0x7, 0xF, 0x1, ...]}  // π approximation
```

**Note:** No floating-point types - they violate algebraic laws. Use `Rational` or `Real` instead.

### 4.2 String Literals

Strings are UTF-8 encoded and delimited by double quotes:

```loom
"Hello, World!"
"UTF-8 support: 你好世界"
"Escape sequences: \n\t\\"
```

**Implementation:** Heap-allocated, null-terminated for C FFI compatibility.

---

## 5. Symbols and Keywords

### 5.1 Atoms (Identifiers)

Atoms can be:
- **Alphanumeric:** `foo`, `x1`, `myFunction`, `List`
- **Symbolic:** `+`, `*`, `==`, `>`, `<=>`, `∇`, `˘`
- **Mixed:** `map'`, `x_prime`, `fold_left`

**Rules:**
- Case-sensitive: `List` ≠ `list`
- No reserved keywords (except structural forms)
- Can start with Unicode characters

### 5.2 Structural Keywords

These introduce structural forms:

| Keyword | Purpose | Example |
|---------|---------|---------|
| `fn` | Function definition | `fn{add, {x, y}, +(x, y)}` |
| `let` | Local binding | `let{x, 42, body}` |
| `if` | Conditional | `if{cond, then, else}` |
| `match` | Pattern matching | `match{value, cases...}` |
| `struc` | Structure definition | `struc{Point, {x: Int, y: Int}}` |
| `impl` | Implementation | `impl{Eq, Point, {...}}` |
| `law` | Law definition | `law{assoc, rtl_formula}` |
| `import` | Module import | `import{stdlib/list}` |

---

## 6. Comments and File Structure

### 6.1 Comments

```loom
// Line comment

/* Block comment
   can span multiple lines */

/* Nested /* comments */ are supported */
```

### 6.2 Import Syntax

```loom
import{stdlib/carriers/option}
import{stdlib/implementations/list}
```

**Resolution Strategy:**
1. Check project root: `./path/to/module.loom`
2. Check stdlib: `stdlib/path/to/module.loom`
3. Check installed packages: `~/.loom/packages/name/...`

### 6.3 File Structure Convention

```loom
// imports at top
import{stdlib/carriers/option}

// structure definitions
struc{Point, {x: Int, y: Int}}

// functions
fn{distance, {p1, p2}, ...}

// main entry point (optional)
fn{main, {}, ...}
```

---

## 7. Getting Started

### 7.1 Installation

```bash
git clone https://github.com/loom-lang/loom1
cd loom1
cargo build --release
```

### 7.2 Hello World

```loom
// hello.loom
fn{main, {},
  loom_print{"Hello, Loom!"}}
```

```bash
$ loom run hello.loom
Hello, Loom!
```

### 7.3 Factorial Example

```loom
fn{factorial, {n, acc},
  if{builtin_int_eq{n, 0},
    acc,
    factorial{builtin_int_sub{n, 1}, builtin_int_mul{acc, n}}}}

fn{main, {},
  let{result, factorial{10, 1},
    loom_print_int{result}}}
```

```bash
$ loom run factorial.loom
3628800
```

### 7.4 Structure Example

```loom
struc{Point, {x: Int, y: Int}}

fn{manhattan_distance, {p1, p2},
  +(builtin_int_abs{-(p1.x, p2.x)},
    builtin_int_abs{-(p1.y, p2.y)})}

fn{main, {},
  let{a, Point{0, 0},
    let{b, Point{3, 4},
      loom_print_int{manhattan_distance{a, b}}}}}
```

---

## 8. Comparison to Other Languages

| Feature | Loom | OCaml | Haskell | Lean | Rust |
|---------|------|-------|---------|------|------|
| **Syntax** | S-expressions | ML-style | Haskell-style | Lean-style | C-style |
| **Algebraic Basis** | Carriers + Contracts | Modules | Type classes | Dependent types | Traits |
| **Proof Carrying** | ✅ Yes | ❌ No | ❌ No | ✅ Yes | ❌ No |
| **Optimization** | Meta-algorithmic | Manual | GHC | Proof simplification | LLVM |
| **Memory Model** | Affine carriers | GC | GC | GC | Ownership |
| **Self-Hosting** | ⏳ Phase 17 | ✅ Yes | ✅ Yes | ✅ Yes | ✅ Yes |

**Closest Analogs:**
- **Like OCaml:** Functional, ML-inspired, pragmatic
- **Like Lean:** Proof-carrying, theorem-prover integration
- **Like Rust:** Affine resource semantics, move semantics
- **Unique:** Meta-algorithmic discovery (LoomLab), pure Structure/Relation foundations

---

## 9. Language Primitives (Master Reference)

This section provides the canonical listing of all language primitives implemented in Loom. Each primitive is classified by category, with implementation references.

### 9.1 Data Primitives (Value Types)

| Primitive | Type | Description | Implementation |
|-----------|------|-------------|----------------|
| `Int` | `i64` | 64-bit signed integer | `src/compiler/value.rs:24` |
| `Bool` | `bool` | Boolean (true/false) | `src/compiler/value.rs:20` |
| `Rational` | `(i64, i64)` | Exact rational (numerator/denominator, GCD-normalized) | `src/compiler/value.rs:27` |
| `Unit` | `()` | Terminal object (single inhabitant) | `src/compiler/value.rs:45` |
| `String` | heap-allocated | UTF-8 string literal | `src/pcg/node.rs:564` |
| `Symbolic` | `String` | Unbound variable (for law verification) | `src/compiler/value.rs:31` |

**Note:** Floating-point types are intentionally excluded—they violate algebraic laws. Use `Rational` or continued-fraction `Real` instead.

### 9.2 Composite Types (Products & Coproducts)

| Primitive | Syntax | Categorical Role | Implementation |
|-----------|--------|------------------|----------------|
| `Pair` | `(A, B)` | Product type A × B | `src/compiler/value.rs:39` |
| `Sum` | `Left(A) \| Right(B)` | Coproduct type A + B | `src/compiler/value.rs:51` |
| `List<A>` | `Nil \| Cons(A, List<A>)` | Recursive ADT | `stdlib/carriers/list.loom` |
| `Option<A>` | `None \| Some(A)` | Nullable type | `stdlib/carriers/option.loom` |
| `Result<A,E>` | `Ok(A) \| Err(E)` | Error handling | `stdlib/carriers/result.loom` |

### 9.3 Categorical Combinators (CCC Primitives)

The foundation of Loom's categorical semantics. These implement a Cartesian Closed Category.

#### Core Morphisms

| Combinator | Type Signature | Laws | Implementation |
|------------|----------------|------|----------------|
| `id` | `A → A` | `id ∘ f = f = f ∘ id` | `src/egraph/language.rs:28` |
| `compose` | `(B → C) × (A → B) → (A → C)` | `(h ∘ g) ∘ f = h ∘ (g ∘ f)` | `src/egraph/language.rs:27` |

#### Products (Cartesian Structure)

| Combinator | Type Signature | Laws | Implementation |
|------------|----------------|------|----------------|
| `fanout` | `(A → B) × (A → C) → (A → B × C)` | `⟨f, g⟩ = (f △ g)` | `src/egraph/language.rs:28` |
| `fst` | `A × B → A` | `fst ∘ ⟨f, g⟩ = f` | `src/egraph/language.rs:29` |
| `snd` | `A × B → B` | `snd ∘ ⟨f, g⟩ = g` | `src/egraph/language.rs:30` |
| `pair` | `A × B → A × B` | Constructor | `src/egraph/language.rs:31` |

#### Exponentials (Closed Structure)

| Combinator | Type Signature | Laws | Implementation |
|------------|----------------|------|----------------|
| `curry` | `(A × B → C) → (A → B → C)` | `uncurry(curry(f)) = f` | `src/egraph/language.rs:34` |
| `uncurry` | `(A → B → C) → (A × B → C)` | `curry(uncurry(g)) = g` | `src/egraph/language.rs:35` |
| `eval` | `(A → B) × A → B` | Application morphism | `src/egraph/language.rs:36` |

#### Coproducts (Sum Types)

| Combinator | Type Signature | Laws | Implementation |
|------------|----------------|------|----------------|
| `inl` | `A → A + B` | Left injection | `src/egraph/language.rs:39` |
| `inr` | `B → A + B` | Right injection | `src/egraph/language.rs:40` |
| `case` | `(A → C) × (B → C) → (A + B → C)` | `case(f, g) ∘ inl = f` | `src/egraph/language.rs:41` |

#### Fixed Point (Recursion)

| Combinator | Type Signature | Property | Implementation |
|------------|----------------|----------|----------------|
| `fix` | `(A → A) → A` | `fix(f) = f(fix(f))` | `src/egraph/language.rs:44` |
| `select` | `Bool × A × A → A` | If-then-else (derived from case) | `src/egraph/language.rs:47` |

### 9.4 Arithmetic & Comparison Primitives

| Operation | Symbol | Type | Laws | Implementation |
|-----------|--------|------|------|----------------|
| `add` | `+` | `Int × Int → Int` | Associative, Commutative, Identity(0) | `src/egraph/language.rs:50` |
| `sub` | `-` | `Int × Int → Int` | Inverse of add | `src/egraph/language.rs:51` |
| `mul` | `*` | `Int × Int → Int` | Associative, Commutative, Identity(1) | `src/egraph/language.rs:52` |
| `div` | `/` | `Int × Int → Int` | Integer division | `src/egraph/language.rs:53` |
| `mod` | `%` | `Int × Int → Int` | Modulo | `src/egraph/language.rs:54` |
| `neg` | `-` | `Int → Int` | Unary negation | `src/egraph/language.rs:68` |
| `abs` | `abs` | `Int → Int` | Absolute value | `src/egraph/language.rs:69` |
| `min` | `min` | `Int × Int → Int` | Minimum | `src/egraph/language.rs:72` |
| `max` | `max` | `Int × Int → Int` | Maximum | `src/egraph/language.rs:73` |
| `eq` | `==` | `A × A → Bool` | Equality test | `src/egraph/language.rs:57` |
| `lt` | `<` | `Int × Int → Bool` | Less than | `src/egraph/language.rs:58` |
| `gt` | `>` | `Int × Int → Bool` | Greater than | `src/egraph/language.rs:59` |
| `le` | `<=` | `Int × Int → Bool` | Less or equal | `src/egraph/language.rs:60` |
| `ge` | `>=` | `Int × Int → Bool` | Greater or equal | `src/egraph/language.rs:61` |

### 9.5 Boolean & Bitwise Primitives

| Operation | Symbol | Type | Laws | Implementation |
|-----------|--------|------|------|----------------|
| `and` | `∧` | `Bool × Bool → Bool` | Associative, Commutative | `src/egraph/language.rs:62` |
| `or` | `∨` | `Bool × Bool → Bool` | Associative, Commutative | `src/egraph/language.rs:63` |
| `xor` | `⊕` | `Bool × Bool → Bool` | Associative, Commutative | `src/egraph/language.rs:64` |
| `not` | `¬` | `Bool → Bool` | Involution | `src/egraph/language.rs:65` |
| `shl` | `<<` | `Int × Int → Int` | Left bit shift | `src/egraph/language.rs:55` |
| `shr` | `>>` | `Int × Int → Int` | Right bit shift | `src/egraph/language.rs:56` |

### 9.6 Higher-Order Primitives (Functorial)

| Operation | Type Signature | Laws | Implementation |
|-----------|----------------|------|----------------|
| `map` | `(A → B) × F<A> → F<B>` | Functor: `map(id) = id`, `map(f∘g) = map(f)∘map(g)` | `src/egraph/language.rs:76` |
| `fold` | `(B × A → B) × B × List<A> → B` | Right fold (catamorphism) | `src/egraph/language.rs:77` |
| `foldl` | `(B × A → B) × B × List<A> → B` | Left fold (tail-recursive) | `src/egraph/language.rs:78` |
| `filter` | `(A → Bool) × List<A> → List<A>` | Keep elements satisfying predicate | `src/egraph/language.rs:79` |

### 9.7 List Primitives

| Operation | Type Signature | Description | Implementation |
|-----------|----------------|-------------|----------------|
| `nil` | `List<A>` | Empty list constructor | `src/egraph/language.rs:82` |
| `cons` | `A × List<A> → List<A>` | Prepend element | `src/egraph/language.rs:83` |
| `reverse` | `List<A> → List<A>` | Reverse list | `src/egraph/language.rs:84` |
| `concat` | `List<A> × List<A> → List<A>` | Concatenate lists | `src/egraph/language.rs:85` |
| `length` | `List<A> → Int` | Count elements | `src/egraph/language.rs:86` |

### 9.8 Monad Operations

| Operation | Type Signature | Laws | Implementation |
|-----------|----------------|------|----------------|
| `pure` | `A → M<A>` | Unit/return | `src/egraph/language.rs:93` |
| `bind` | `M<A> × (A → M<B>) → M<B>` | `bind(pure(a), f) = f(a)` | `src/egraph/language.rs:94` |
| `join` | `M<M<A>> → M<A>` | Flatten | `src/egraph/language.rs:95` |

### 9.9 Recursion Schemes

| Scheme | Type Signature | Description | Implementation |
|--------|----------------|-------------|----------------|
| `cata` | `(F<A> → A) × Fix<F> → A` | Catamorphism (fold) | `src/egraph/language.rs:98` |
| `ana` | `(A → F<A>) × A → Fix<F>` | Anamorphism (unfold) | `src/egraph/language.rs:99` |
| `hylo` | `(F<B> → B) × (A → F<A>) × A → B` | Hylomorphism (fused ana∘cata) | `src/egraph/language.rs:100` |
| `para` | `(F<(Fix<F>, A)> → A) × Fix<F> → A` | Paramorphism (with original) | `src/egraph/language.rs:101` |
| `apo` | `(A → F<Either<Fix<F>, A>>) × A → Fix<F>` | Apomorphism (early termination) | `src/egraph/language.rs:102` |

### 9.10 SIMD Vector Operations (Phase 21)

| Operation | Type Signature | Description | Implementation |
|-----------|----------------|-------------|----------------|
| `vec_pack4` | `(i32,i32,i32,i32) → i32x4` | Pack 4 scalars | `src/egraph/language.rs:115` |
| `vec_pack2` | `(i64,i64) → i64x2` | Pack 2 scalars | `src/egraph/language.rs:116` |
| `vec_splat` | `A → Vec<A>` | Replicate to all lanes | `src/egraph/language.rs:117` |
| `vec_extract` | `Vec<A> × Int → A` | Extract lane | `src/egraph/language.rs:120` |
| `vec_add4/2` | `Vec × Vec → Vec` | Vector addition | `src/egraph/language.rs:123-129` |
| `vec_sub4/2` | `Vec × Vec → Vec` | Vector subtraction | `src/egraph/language.rs:124-130` |
| `vec_mul4/2` | `Vec × Vec → Vec` | Vector multiplication | `src/egraph/language.rs:125-131` |
| `vec_hadd4/2` | `Vec → Scalar` | Horizontal sum (reduction) | `src/egraph/language.rs:133-134` |
| `vec_map4/2` | `(A → B) × Vec<A> → Vec<B>` | Vectorized map | `src/egraph/language.rs:137-138` |
| `vec_fold4/2` | `(B × A → B) × B × Vec<A> → B` | Vectorized fold | `src/egraph/language.rs:139-140` |

### 9.11 Algebraic Laws (Rewrite Rules)

Laws are implemented as e-graph rewrite rules:

| Law | Category | Example | Implementation |
|-----|----------|---------|----------------|
| Associative | Arithmetic | `(a + b) + c = a + (b + c)` | `src/egraph/rules/algebraic.rs:37-49` |
| Identity | Arithmetic | `a + 0 = a`, `a * 1 = a` | `src/egraph/rules/algebraic.rs:30-34` |
| Commutative | Arithmetic | `a + b = b + a` | `src/egraph/rules/algebraic.rs:57-58` |
| Distributive | Arithmetic | `a * (b + c) = a*b + a*c` | `src/egraph/rules/algebraic.rs:135-147` |
| Inverse | Arithmetic | `a - a = 0` | `src/egraph/rules/algebraic.rs:64-84` |
| Functor Identity | Category | `map(id, xs) = xs` | `src/egraph/rules/categorical.rs` |
| Functor Composition | Category | `map(f, map(g, xs)) = map(f∘g, xs)` | `src/egraph/rules/categorical.rs` |
| Monad Left Identity | Category | `bind(pure(a), f) = f(a)` | `src/egraph/rules/monad.rs:29-42` |
| Monad Right Identity | Category | `bind(m, pure) = m` | `src/egraph/rules/monad.rs` |

### 9.12 Mathematical Structures (Contracts)

| Structure | Operations | Laws | Implementation |
|-----------|------------|------|----------------|
| `Monoid` | `identity`, `combine` | Associativity, Identity | `stdlib/contracts/monoid.loom` |
| `Eq` | `eq` | Reflexivity, Symmetry, Transitivity | `stdlib/contracts/eq.loom` |
| `Ord` | `compare` | Total ordering | `stdlib/contracts/ord.loom` |
| `Functor` | `map` | Identity, Composition | `stdlib/categories/Functor.loom` |

### 9.13 Algorithmic Discovery Structures

| Structure | Trait | Axioms | Implementation |
|-----------|-------|--------|----------------|
| `Greedoid<E>` | trait | Empty feasible, Accessibility, Exchange | `src/greedoid/greedoid.rs:40` |
| `Antimatroid<E>` | trait extends Greedoid | Union-closed, Unique basis | `src/greedoid/greedoid.rs:193` |
| `Matroid<E>` | trait extends Greedoid | Hereditary, Exchange, Empty independent | `src/greedoid/matroid.rs:46` |
| `PartitionMatroid<E>` | struct | Partition constraint matroid | `src/greedoid/matroid.rs:282` |

These structures power LoomLab's Scientist role and meta-algorithmic discovery.

### 9.14 Categorical Structures

| Structure | Components | Implementation |
|-----------|------------|----------------|
| `Category` | objects, morphisms, composition, identity | `src/category_theory/category.rs` |
| `Functor` | object map, morphism map, preservation properties | `src/category_theory/functor.rs` |
| `NaturalTransformation` | component morphisms, naturality squares | `src/master_graph/mod.rs:173` |

### 9.15 Primitive Hierarchy Summary

```
┌─────────────────────────────────────────────────────────────────────────┐
│ LEVEL 0: Value Primitives                                               │
│   Int, Bool, Rational, Unit, String, Symbolic                           │
├─────────────────────────────────────────────────────────────────────────┤
│ LEVEL 1: Composite Types                                                │
│   Pair, Sum, List, Option, Result                                       │
├─────────────────────────────────────────────────────────────────────────┤
│ LEVEL 2: Categorical Combinators (CCC)                                  │
│   id, compose, fanout, fst, snd, pair                                   │
│   curry, uncurry, eval                                                  │
│   inl, inr, case, fix, select                                          │
├─────────────────────────────────────────────────────────────────────────┤
│ LEVEL 3: Arithmetic & Logic                                             │
│   add, sub, mul, div, mod, neg, abs, min, max                          │
│   eq, lt, gt, le, ge, and, or, xor, not, shl, shr                      │
├─────────────────────────────────────────────────────────────────────────┤
│ LEVEL 4: Higher-Order                                                   │
│   map, fold, foldl, filter                                             │
│   nil, cons, reverse, concat, length                                   │
├─────────────────────────────────────────────────────────────────────────┤
│ LEVEL 5: Monad & Recursion Schemes                                      │
│   pure, bind, join                                                     │
│   cata, ana, hylo, para, apo                                           │
├─────────────────────────────────────────────────────────────────────────┤
│ LEVEL 6: SIMD (Discovered via Equality Saturation)                      │
│   vec_pack, vec_extract, vec_add, vec_hadd, vec_map, vec_fold          │
├─────────────────────────────────────────────────────────────────────────┤
│ META LEVEL: Algebraic Structures                                        │
│   Greedoid, Antimatroid, Matroid                                       │
│   Category, Functor, NaturalTransformation                             │
│   Monoid, Eq, Ord                                                      │
└─────────────────────────────────────────────────────────────────────────┘
```

---