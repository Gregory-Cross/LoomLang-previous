// docs\specifications\04_compilation_pipeline.md
**Navigation:**
- **Previous:** [03. Algebraic Foundations](03_structure_relation.md)
- **Next:** [05. Runtime and FFI](05_runtime_and_ffi.md)
- **Up:** [Specifications Index](README.md)

---

## Table of Contents

- [4.1 Architectural Overview](#41-architectural-overview)
  - [4.1.1 The Two-Graph System](#411-the-two-graph-system)
  - [4.1.2 Graph Interaction Patterns](#412-graph-interaction-patterns)
  - [4.1.3 Index Coordination](#413-index-coordination)
  - [4.1.4 CompilerPhase Tracking](#414-compilerphase-tracking)
- [4.2 MasterGraph Architecture](#42-mastergraph-architecture)
  - [4.2.1 Three-Tier Build Process](#421-three-tier-build-process)
  - [4.2.2 Hot vs Cold Caching](#422-hot-vs-cold-caching)
- [4.3 Program Structure Graph (PSG)](#43-program-structure-graph-psg)
- [4.4 Program Constraint Graph (PCG)](#44-program-constraint-graph-pcg)
- [4.5 The Compilation Pipeline](#45-the-compilation-pipeline)
  - [Phase 1: Parsing](#phase-1-parsing)
  - [Phase 2: Binding Resolution](#phase-2-binding-resolution)
  - [Phase 3: PSG Extraction](#phase-3-psg-extraction)
  - [Phase 4: Flow Inference](#phase-4-flow-inference)
  - [Phase 5: TCO Detection](#phase-5-tco-detection)
  - [Phase 6: Monomorphization](#phase-6-monomorphization)
  - [Phase 7: Match Desugaring](#phase-7-match-desugaring)
  - [Phase 7.5: Categorical Elaboration](#phase-75-categorical-elaboration)
- [4.6 Code Generation](#46-code-generation)
  - [4.6.1 Cranelift JIT Backend](#461-cranelift-jit-backend)
  - [4.6.2 AOT Backend](#462-aot-backend)
  - [4.6.3 Rust Backend](#463-rust-backend)
  - [4.6.4 Categorical Backend](#464-categorical-backend)

---

## 4.1 Architectural Overview {#spec-4.1}

### 4.1.1 The Two-Graph System {#spec-4.1.1}

✅ **IMPLEMENTED** (Phase 13 ALP Architecture)

Loom uses a **two-graph architecture** where knowledge is partitioned into:

1. **MasterGraph** - Encyclopedic, immutable, shared across compilations
2. **PSG (Program Structure Graph)** - Ephemeral, per-compilation, user-specific

This separation enables:
- Fast incremental compilation (MG cached, PSG rebuilt)
- Encyclopedic law library without per-compilation overhead
- Clear distinction between "what mathematics knows" (MG) and "what this program defines" (PSG)

**Why This Matters:**

Without this two-graph system, developers cannot understand how binding resolution, instance resolution, or law verification actually work. The "two-graph handshake" is THE fundamental pattern of Loom compilation.

### 4.1.2 Graph Interaction Patterns {#spec-4.1.2}

#### The Lazy Handshake Pattern {#spec-4.1.2.1}

When the compiler needs to resolve an operation or verify a law:

1. **Check PSG first** (user-defined structures, implementations)
2. **Fall back to MasterGraph** (built-in carriers, contracts, stdlib)
3. **Never duplicate** - PSG references MG laws by ID, not by copying

**Example workflow:**
```
User writes: fn{map, {f, list}, ...}

Compiler query: "What laws does 'map' obey?"
  → Check PSG.law_claims for local proof
  → If not found, query MG.operation_to_laws index
  → Return: [Functor.identity, Functor.composition]
```

#### Dual-Query Examples

**Example 1: Binding Resolution**
```
Symbol: "Option"
  → PSG.check("Option") → Not found
  → MasterGraph.check("Option") → Found (built-in carrier)
  → Result: Bind to MG.carriers["Option"]
```

**Example 2: Instance Resolution**
```
Contract: Show<MyCustomType>
  → PSG.implementations["Show"].find(MyCustomType) → Found!
  → Result: Use user's impl
```

**Example 3: Law Verification**
```
Operation: user_map (custom functor)
Claim: "obeys Functor.identity"
  → PSG.law_claims[user_map] → Contains proof node
  → Verify proof against MG.laws["Functor.identity"]
  → Result: Verified ✓
```

### 4.1.3 Index Coordination

✅ **IMPLEMENTED** (Phase 13 ALP Architecture)

**MasterGraph maintains:**
- `operation_to_laws: HashMap<OperationId, HashSet<RelationId>>`
  Maps operations like "map" to applicable laws

**PSG maintains:**
- `law_claims: HashMap<PCGNodeId, Vec<LawClaim>>`
  User's explicit law proofs for their implementations

**Query Pattern:**
```rust
fn get_laws_for_operation(op: &str) -> Vec<Law> {
    // 1. Check PSG for user proofs
    if let Some(claims) = psg.law_claims.get(op) {
        return claims;
    }

    // 2. Fall back to MasterGraph
    if let Some(law_ids) = master_graph.operation_to_laws.get(op) {
        return law_ids.iter().map(|id| mg.get_law(*id)).collect();
    }

    // 3. No laws found
    vec![]
}
```

**Implementation Evidence:**
- `src/master_graph/graph.rs:110` - operation_to_laws index
- `src/psg/graph.rs:76` - law_claims HashMap
- `src/pcg/phases/binding.rs` - Dual-query resolver
- `src/compiler/instance.rs` - PSG-first instance search

---

### 4.1.4 CompilerPhase Tracking {#spec-4.1.4}

✅ **IMPLEMENTED** (Week 8 - Jenkins Ruling #4)

**INVARIANT-4.1.4a (Phase Monotonicity):** PCG phase can only advance forward (Surface → Categorical → Optimized → Codegen), never backward.

**INVARIANT-4.1.4b (Phase Consistency):** All nodes in a PCG must be consistent with the current phase. A Categorical-phase PCG cannot contain Surface nodes (Lambda, Apply).

**Motivation:** A mixed-phase graph is a bug, not a feature. The compiler must enforce that graph nodes are consistent at each compilation stage.

**Implementation** (`src/pcg/graph.rs`):
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CompilerPhase {
    Surface,      // Parser output through match desugaring
    Categorical,  // After categorical elaboration (Week 8)
    Optimized,    // After optimization passes (future)
    Codegen,      // During backend-specific lowering
}

pub struct ProgramCausalGraph {
    nodes: Vec<PCGNode>,
    edges: Vec<PCGEdge>,
    pub phase: CompilerPhase,  // Week 8: Global phase field
}
```

**Phase Transition API:**

```rust
// Forward-only transitions (enforced at runtime)
pcg.transition_to(CompilerPhase::Categorical)?;  // OK: Surface → Categorical
pcg.transition_to(CompilerPhase::Surface)?;      // ERROR: Cannot go backward

// Phase assertions (for compiler passes)
pcg.assert_phase(CompilerPhase::Categorical)?;     // Exact phase required
pcg.assert_min_phase(CompilerPhase::Categorical)?; // Minimum phase required

// Query current phase
let current = pcg.get_phase();
```

**Phase Invariants:**

| Phase | Valid Node Types | Invalid Operations |
|-------|------------------|-------------------|
| **Surface** | Symbol, Lambda, Apply, Let, If, Match | Cannot compile to native code |
| **Categorical** | Cat* variants (15 types) | Cannot use surface operations |
| **Optimized** | Categorical + optimized | Cannot change semantics |
| **Codegen** | Backend-specific IR | Cannot add new nodes |

**Enforcement Example** (`src/codegen/categorical_backend.rs`):
```rust
pub fn compile_node(
    &mut self,
    pcg: &ProgramCausalGraph,
    node: NodeId,
) -> Result<fn(i64, i64) -> i64> {
    // Bertram's Safety Check: Reject surface PCG
    pcg.assert_min_phase(CompilerPhase::Categorical)?;

    // ... compile categorical nodes to Cranelift IR ...
}
```

**Benefits:**
1. **Early Error Detection** - Mixed-phase bugs caught at transition time
2. **Self-Documenting Code** - Phase requirements explicit in function signatures
3. **Optimization Safety** - Prevents applying wrong transforms to wrong phase
4. **Debugging Aid** - Phase logged in error messages

**Implementation Evidence:**
- `src/pcg/graph.rs:45-85` - CompilerPhase enum and transition methods
- `src/codegen/categorical_backend.rs:120` - Phase enforcement in backend
- `tests/categorical_backend.rs` - All tests verify phase discipline

---

## 4.2 MasterGraph Architecture

### 4.2.1 Three-Tier Build Process

✅ **IMPLEMENTED** (Week 6 Architecture Update)

The MasterGraph uses a three-tier build process to balance performance with completeness:

**Tier 0: Developer-Time (Manual, Rare)**
- **Input:** Lean mathlib4 (Lean theorem prover library)
- **Tool:** Lean Exporter (custom Lean plugin)
- **Output:** `mastergraph/mathlib.json` (270 MB JSON)
- **Frequency:** Only when mathlib updates (~monthly)
- **Duration:** ~15 minutes

**Tier 1: Build-Time (Automatic, Per Build)**
- **Input:** `mathlib.json`
- **Tool:** `build.rs` (Rust build script)
- **Output:**
  - `mastergraph.cache` (hot cache, always loaded)
  - `laws.bin` (cold cache, lazy loaded)
- **Frequency:** Every `cargo build`
- **Duration:** ~42 seconds
- **Optimization:** Incremental (only rebuilds if JSON changed)

**Tier 2: User-Time (Runtime, Per Execution)**
- **Input:** Embedded caches (via `include_bytes!()`)
- **Tool:** loomc startup code
- **Output:** In-memory MasterGraph
- **Frequency:** Every `loomc` invocation
- **Duration:** <10ms (target)
- **Method:** Zero-copy deserialization from embedded binary

### 4.2.2 Hot vs Cold Caching

**Hot Cache (`mastergraph.cache`):**
- Contains: High-frequency carriers (Int, Bool, List, Option, Functor, Monad)
- Size: ~5 MB compressed
- Always loaded: Embedded in loomc binary
- Access pattern: Checked on EVERY binding resolution

**Cold Cache (`laws.bin`):**
- Contains: Full law proofs, rarely-used carrier details
- Size: ~50 MB compressed
- Lazy loaded: Only by SemanticNavigator when needed
- Access pattern: CompTime evaluation, law verification

**Zero-Cost Embedding:**

```rust
// In loomc binary:
static MASTERGRAPH_HOT: &[u8] = include_bytes!("../mastergraph.cache");
static MASTERGRAPH_COLD: &[u8] = include_bytes!("../laws.bin");

// At startup:
let mg = MasterGraph::deserialize_hot(MASTERGRAPH_HOT)?; // <10ms
// Cold cache loaded only if needed:
if comptime_block_encountered {
    mg.load_cold_cache(MASTERGRAPH_COLD)?;
}
```

**Performance Characteristics:**

| Operation | Time | Notes |
|-----------|------|-------|
| Tier 0 (Lean export) | ~15 min | Rare (manual trigger) |
| Tier 1 (Cache build) | ~42 sec | Per cargo build (incremental) |
| Tier 2 (Cache load) | <10 ms | Per loomc invocation |
| Binding lookup (hot) | ~50 ns | Amortized via HashMap |
| Law verification (cold) | ~5 µs | Lazy load on first use |

**Why This Architecture?**

**Avoids:**
- ❌ Runtime JSON parsing (too slow - would be ~500ms)
- ❌ Rebuild on every loomc invocation (too slow - would be ~42s)
- ❌ Shipping 270MB JSON with loomc binary (too large)

**Achieves:**
- ✅ Fast loomc startup (<10ms cache load)
- ✅ Small binary size (mastergraph adds ~6 MB)
- ✅ Incremental builds (cache only rebuilds if mathlib.json changes)
- ✅ Lazy loading (cold cache only if needed)

---

## 4.3 Program Structure Graph (PSG)

✅ **IMPLEMENTED** (Phase 3 of pipeline)

The PSG stores **user-defined** program elements extracted from the source code:

**Contents:**
- Structure definitions (`struc{...}`)
- Contract implementations (`impl{...}`)
- Top-level functions (`fn{...}`)
- Law claims (user proofs)

**Purpose:**
- Provides carrier information for monomorphization
- Stores constructor metadata for pattern matching
- Maintains user's law proofs for verification
- Enables instance resolution

**Implementation:** `src/psg/petgraph_builder.rs`

**Related Sections:**
- See [4.1.1](#411-the-two-graph-system) for PSG/MasterGraph interaction
- See [Phase 3](#phase-3-psg-extraction) for extraction process
- See [Phase 6](#phase-6-monomorphization) for PSG usage in monomorphization

---

## 4.4 Program Constraint Graph (PCG) {#spec-4.4}

✅ **IMPLEMENTED** (Core data structure)

**INVARIANT-4.4a (Node Uniqueness):** Each PCGNode has a unique NodeId within its graph.

**INVARIANT-4.4b (Edge Validity):** All edge endpoints must reference valid NodeIds.

**INVARIANT-4.4c (Root Marking):** Every PCG must have at least one root node marked.

The PCG is the **primary intermediate representation** used throughout compilation:

**Node Types:**
- Lambda, Apply, Let, If
- Symbol (variable references)
- Literal (constants)
- Structure, Constructor
- Match, Case

**Edge Types:**
- **Parent** - AST structure (Phase 1)
- **Binding** - Name resolution (Phase 2)
- **DataFlow** - Value flow (Phase 4)
- **Causal** - Operation sequencing (Phase 4)

**Progressive Enrichment:**
Parser creates minimal PCG with only Parent edges, then each phase adds specific edge types.

**Implementation:** `src/pcg/node.rs`, `src/pcg/graph.rs`

---

## 4.5 The Compilation Pipeline

### Overview

✅ **IMPLEMENTED** (Week 8: 8 phases including categorical elaboration)

Loom compilation consists of **8 sequential phases** (Phases 1-7.5) that progressively enrich a skeletal PCG into a fully-linked, optimized program ready for codegen.

**Week 8 Update:** Phase 7.5 (Categorical Elaboration) added to transform higher-order functions into categorical combinators, enabling native code generation for first-class functions.

**Key Principle: Progressive Enrichment**
- Parser creates minimal PCG (Parent edges only)
- Each phase adds specific edge types or annotations
- Later phases depend on earlier phases' work
- No phase is skipped (even if seemingly "unnecessary")

### Phase Sequence

```
Source Code (.loom files)
    ↓
[Phase 1] PARSING → Skeletal PCG (Parent edges only)
    ↓
[Phase 2] BINDING → + Binding edges (name resolution)
    ↓
[Phase 3] PSG EXTRACTION → Program structure graph built
    ↓
[Phase 4] FLOW INFERENCE → + DataFlow + Causal edges
    ↓
[Phase 5] TCO DETECTION → Mark tail-recursive lambdas
    ↓
[Phase 6] MONOMORPHIZATION → Resolve generics, compute layouts
    ↓
[Phase 7] MATCH DESUGARING → Expand match{} to if/let
    ↓
[Phase 7.5] CATEGORICAL ELABORATION → Transform to Cat* combinators (Week 8)
    ↓
Code Generation (categorical_backend.rs or cranelift_backend.rs)
```

---

### Phase 1: Parsing

**Input:** Source code (.loom files)
**Output:** Skeletal PCG with Parent edges only
**Implementation:** `src/parser/parser.rs`

**What It Does:**
- Tokenize source (lexer)
- Parse S-expressions into PCG nodes
- Create Parent edges (AST structure)
- Assign spans (file:line:col) for error reporting

**What It Does NOT Do:**
- Resolve names (that's Phase 2)
- Infer value spaces (that's Phase 6)
- Add data flow edges (that's Phase 4)

**Example Output:**
```
fn{add, {x, y}, builtin_int_add{x, y}}

PCG Nodes:
  [1] Lambda(name="add", params=[2,3], body=4)
  [2] Symbol(name="x")
  [3] Symbol(name="y")
  [4] Apply(func=5, args=[6,7])
  [5] Symbol(name="builtin_int_add")  // Not yet resolved!
  [6] Symbol(name="x")
  [7] Symbol(name="y")

Edges: Parent only (1→2, 1→3, 1→4, etc.)
```

---

### Phase 2: Binding Resolution {#spec-4.5.2}

**INVARIANT-4.5.2a (PSG-First Resolution):** The binding resolver must check PSG before MasterGraph for all symbol resolution.

**INVARIANT-4.5.2b (Scope Ordering):** Local scope (parameters, let bindings) takes precedence over PSG and MasterGraph.

**INVARIANT-4.5.2c (Binding Edge Validity):** Every Binding edge must point to a valid definition node.

**Input:** Skeletal PCG from Phase 1
**Output:** PCG with Binding edges added
**Implementation:** `src/pcg/phases/binding.rs`

**What It Does:**
- Resolve symbols to their definitions
- Add Binding edges from uses to definitions
- Check PSG first, fall back to MasterGraph
- Detect undefined references

**The Dual-Query Pattern:**
```
For each Symbol node:
  1. Check local scope (parameters, let bindings)
  2. Check PSG (user-defined functions, structures)
  3. Check MasterGraph (built-ins: Int, List, map, etc.)
  4. If not found → BindingError
```

**Example After Phase 2:**
```
[5] Symbol(name="builtin_int_add")
    ↓ Binding edge
    [MG] Builtin function "builtin_int_add"

[6] Symbol(name="x")
    ↓ Binding edge
    [2] Parameter "x"
```

**Phase 16.5 Enhancement:**
Errors now show file:line:col:
```
Error: Undefined reference: foo at myfile.loom:42:15
```

**Related Sections:**
- See [Section 7.3 (Error Reporting)](../SPECIFICATION_ADDITIONS_AND_EDITS.md#14-add-section-73-error-reporting-and-diagnostics) for error message formats
- See [4.1.2](#412-graph-interaction-patterns) for dual-query details

---

### Phase 3: PSG Extraction

**Input:** PCG with binding edges
**Output:** Program Structure Graph (PSG) populated
**Implementation:** `src/psg/petgraph_builder.rs`

**What It Does:**
- Find all `struc{...}` nodes → Extract to PSG as StructureNode
- Find all `impl{...}` nodes → Extract to PSG as ImplementationNode
- Find all `fn{...}` nodes → Extract to PSG as FunctionNode
- Build PSG.law_claims index for local proofs

**Why This Phase Exists:**
Phase 6 (Monomorphization) needs PSG to look up structure field layouts and constructor information. PSG must be built BEFORE monomorphization.

**Example:**
```loom
struc{Option, [A], [
  Some{value: A},
  None{}
]}
```

Becomes PSG entry:
```
StructureNode {
  name: "Option",
  value_space_params: ["A"],
  constructors: [
    Constructor { name: "Some", fields: [("value", A)] },
    Constructor { name: "None", fields: [] }
  ]
}
```

---

### Phase 4: Flow Inference {#spec-4.5.4}

**INVARIANT-4.5.4a (DataFlow Completeness):** Every value definition must have DataFlow edges to all its uses.

**INVARIANT-4.5.4b (Causal Ordering):** Causal edges must respect evaluation order - effects cannot happen before their dependencies.

**Input:** PCG with PSG populated
**Output:** PCG with DataFlow and Causal edges
**Implementation:** `src/pcg/phases/flow.rs` (29,904 lines)

**What It Does:**
- Add DataFlow edges from definitions to uses
- Add Causal edges for operation sequencing
- Enable lifetime analysis (who owns this value?)
- Enable dead code detection

**Example:**
```loom
let{x, 42,
  let{y, builtin_int_add{x, 10},
    y}}
```

DataFlow edges:
```
[x definition] → DataFlow → [x use in add]
[add result] → DataFlow → [y definition]
[y definition] → DataFlow → [y use in return]
```

**Related Sections:**
- See [Section 03 (Algebraic Foundations)](03_structure_relation.md) for lifetime analysis details

---

### Phase 5: TCO Detection {#spec-4.5.5}

✅ **IMPLEMENTED** (Phase 15 Week 1)

**INVARIANT-4.5.5a (Tail Position Soundness):** A call is in tail position only if it is the last operation before return.

**INVARIANT-4.5.5b (Branch Coverage):** For conditionals, ALL branches must be in tail position for the call to be considered tail-recursive.

**Input:** PCG with flow edges
**Output:** Lambda nodes annotated with `is_tail_recursive: bool`
**Implementation:** `src/pcg/phases/tco_detector.rs` (303 lines)

**What It Does:**
- Analyze Lambda nodes for tail recursion
- Mark tail-recursive functions with flag
- Codegen will generate loops instead of recursion

**Algorithm:**
```
fn is_tail_recursive(lambda):
  1. Find all Apply nodes in function body
  2. Check if Apply is in "tail position" (last operation)
  3. Check if Apply calls the same function (self-recursion)
  4. If yes → set is_tail_recursive = true
```

**Example:**
```loom
fn{factorial, {n, acc},
  if{builtin_int_eq{n, 0},
    acc,
    factorial{builtin_int_sub{n, 1}, builtin_int_mul{acc, n}}}}
    // ^^^^^^^^^ tail call - will be optimized to loop
```

**Performance:** ~341µs overhead (tested with 200-city TSP)

**Related Sections:**
- See [Section 6.4 (Tail Call Optimization)](06_optimization.md#64-tail-call-optimization) for detailed TCO coverage

---

### Phase 6: Monomorphization

**Input:** PCG with generic value spaces
**Output:** PCG with concrete value spaces and layouts
**Implementation:** `src/compiler/monomorphization.rs` (45,417 lines)

**What It Does:**
- Resolve value space parameters: `List<A>` → `List<Int>`
- Compute memory layouts (size, alignment, padding)
- Mark recursive carriers (`is_recursive: bool`)
- Generate constructor tags for pattern matching

**Example:**
```loom
fn{map, {f, list}, ...}  // Generic over f: A -> B, list: List<A>

// After monomorphization:
fn{map_int_to_string, {f, list}, ...}
  // f: Int -> String
  // list: List<Int>
  // Layout: List<Int> = 16 bytes (8-byte tag + 8-byte data pointer)
```

**Layout Algorithm:**
```
Layout(Int) = 8 bytes
Layout(Bool) = 1 byte
Layout(struc{T, fields}) = sum(Layout(field)) + padding for alignment
```

**Related Sections:**
- See [Section 03 (Algebraic Foundations)](03_structure_relation.md) for monomorphization details
- See [4.3](#43-program-structure-graph-psg) for PSG usage

---

### Phase 7: Match Desugaring

**Input:** PCG with match{} nodes
**Output:** PCG with match{} expanded to if/let cascades
**Implementation:** `src/compiler/match_desugar.rs` (33,966 lines)

**What It Does:**
- Transform match{} into nested if/let expressions
- Extract constructor patterns from PSG
- Generate tag checks and field extractions
- Verify exhaustiveness

**Example Transformation:**
```loom
// Before:
match{list,
  Nil() => 0,
  Cons(h, t) => builtin_int_add{h, 1}}

// After:
let{tag, get_tag{list},
  if{builtin_int_eq{tag, 0},  // Nil tag = 0
    0,
    // Cons tag = 1
    let{h, get_field{list, 0},
      let{t, get_field{list, 1},
        builtin_int_add{h, 1}}}}}
```

---

### Phase 7.5: Categorical Elaboration

✅ **IMPLEMENTED** (Week 8 - Iron Bridge)

**Input:** Surface PCG (after match desugaring)
**Output:** Categorical PCG with Cat* node variants
**Implementation:** `src/compiler/categorical_elaboration.rs`

**What It Does:**
- Transforms higher-order functions (lambdas, applications) into categorical combinators
- Uses **bracket abstraction** (Turner's algorithm) to eliminate lambda variables
- Converts surface PCG nodes to CCC morphisms (Cartesian Closed Category)
- Transitions PCG from `CompilerPhase::Surface` to `CompilerPhase::Categorical`

**Why It Exists:**

Categorical combinators have **direct, systematic compilation to machine code** via Cranelift. This enables:
1. **First-class functions** compiled to native code (not just interpreted)
2. **Mathematically proven correctness** - category theory guarantees
3. **Uniform compilation** - all higher-order operations use same categorical primitives

**The 15 Categorical Combinators:**

| Combinator | Category Theory | Example |
|------------|-----------------|---------|
| CatIdentity | id : A → A | Returns input unchanged |
| CatCompose | f ∘ g | Sequential application |
| CatFanout | ⟨f, g⟩ | Apply both f and g, return pair |
| CatFst | π₁ : A×B → A | First projection |
| CatSnd | π₂ : A×B → B | Second projection |
| CatUnit | () | Terminal object |
| CatInl | inl : A → A+B | Left injection |
| CatInr | inr : B → A+B | Right injection |
| CatCase | [f, g] | Sum elimination |
| CatSelect | if-then-else | Conditional branching |
| CatPrimitive | Builtin ops | FFI calls (add, mul, etc.) |
| CatConstant | const(x) | Constant function |
| CatCurry | curry(f) | Partial application |
| CatUncurry | uncurry(g) | Inverse of curry |
| CatEval | eval(f, x) | Apply closure |
| CatFix | fix(f) | Recursive fixed point |

**Example Transformation:**

Surface PCG:
```loom
fn{add1, {x}, builtin_int_add{x, 1}}
```

Categorical PCG (after elaboration):
```rust
CatCompose {
  outer: CatPrimitive { name: "add", arity: 2 },
  inner: CatFanout {
    left: CatIdentity,           // Pass through x
    right: CatConstant { value: Int(1) }
  }
}
```

**Bracket Abstraction Algorithm:**

Turner's algorithm systematically eliminates lambda variables:
```
Transformation Rules:
1. λx. x           ⟹  I                    (Identity)
2. λx. E   (x∉E)   ⟹  K E                  (Constant)
3. λx. E F         ⟹  S (λx.E) (λx.F)      (Application)
4. λx. λy. E       ⟹  λx. (λy. E)          (Nested)
```

**CompilerPhase Transition:**
```rust
// Before elaboration
pcg.phase == CompilerPhase::Surface

// Elaborate to categorical
let categorical_pcg = BracketAbstractor::elaborate(pcg)?;

// After elaboration
categorical_pcg.phase == CompilerPhase::Categorical
```

**Related Implementations:**
- `src/compiler/categorical_elaboration.rs` - Bracket abstraction
- `src/pcg/categorical_interpreter.rs` - Categorical execution
- `src/codegen/categorical_backend.rs` - Cranelift compilation
- `tests/categorical_equivalence.rs` - Correctness (6/6 passing)
- `tests/categorical_backend.rs` - Native code (13/13 passing)

**Related Documentation:**
- See [docs/WEEK_8_IRON_BRIDGE_COMPLETE.md](../../WEEK_8_IRON_BRIDGE_COMPLETE.md) for full architecture
- See [docs/WEEK_8_LCG_DEPRECATION.md](../../WEEK_8_LCG_DEPRECATION.md) for migration guide
- See [Section 4.1.4](#414-compilerphase-tracking) for phase discipline

---

### Phase Dependencies (Why Order Matters)

```
Binding (Phase 2) needs: Parsed PCG
  ↓
PSG Extraction (Phase 3) needs: Binding edges to find struc/impl/fn nodes
  ↓
Flow Inference (Phase 4) needs: PSG for carrier information
  ↓
TCO Detection (Phase 5) needs: Flow edges to find tail positions
  ↓
Monomorphization (Phase 6) needs: PSG for structure layouts
  ↓
Match Desugaring (Phase 7) needs: PSG for constructor tags
  ↓
Categorical Elaboration (Phase 7.5) needs: Desugared PCG (no match{} nodes)
```

**Cannot Reorder:** Each phase depends on previous phases' work.

### Implementation Evidence

**Entry point:** `src/cli.rs:299-350`
```rust
// Actual pipeline as of Week 8
let pcg = parser.parse_to_pcg()?;                     // Phase 1: Parsing
let pcg = BindingResolver::resolve(pcg)?;             // Phase 2: Binding
let psg = PSGBuilder::extract(&pcg)?;                 // Phase 3: PSG Extraction
let pcg = FlowInferer::infer(pcg, &psg)?;             // Phase 4: Flow Inference
let pcg = TcoDetector::detect_and_mark(pcg)?;         // Phase 5: TCO Detection
let pcg = MonomorphizationPass::run(pcg, &psg)?;      // Phase 6: Monomorphization
let pcg = desugar_match_nodes(pcg, &psg)?;            // Phase 7: Match Desugaring

// Week 8: Categorical elaboration (optional, for higher-order functions)
let pcg = if should_elaborate {
    let categorical_pcg = BracketAbstractor::elaborate(pcg)?;  // Phase 7.5
    categorical_pcg.assert_phase(CompilerPhase::Categorical)?;
    categorical_pcg
} else {
    pcg
};

// Code generation (categorical or surface backend)
compile_to_jit(pcg)?;                                 // Codegen
```

**Week 8 New Files:**
- `src/compiler/categorical_elaboration.rs` - Bracket abstraction
- `src/pcg/categorical_interpreter.rs` - Categorical execution
- `src/codegen/categorical_backend.rs` - Cranelift compilation of Cat* nodes
- `src/compiler/value.rs` - GraphClosure variant
- `tests/categorical_backend.rs` - Native code tests (13/13 passing)
- `tests/categorical_equivalence.rs` - Semantics preservation (6/6 passing)

---

## 4.6 Code Generation

After Phase 7.5 (or Phase 7 for non-categorical code), the PCG is passed to one of four backends:

### 4.6.1 Cranelift JIT Backend

✅ **IMPLEMENTED**

**Implementation:** `src/codegen/cranelift_backend.rs`

**Features:**
- Compiles to machine code in memory
- Used by `loom run`
- ~10ms compile time for small programs
- Zero-cost FFI to Rust runtime

**Use Cases:**
- Interactive development
- REPL execution
- Testing and debugging

### 4.6.2 AOT Backend

✅ **IMPLEMENTED**

**Implementation:** `src/codegen/aot_backend.rs`

**Features:**
- Generates standalone executable
- Used by `loom build`
- Optimized for production deployment

**Use Cases:**
- Production binaries
- Distribution to end users
- Maximum performance

### 4.6.3 Rust Backend

✅ **IMPLEMENTED**

**Implementation:** `src/codegen/rust_backend.rs`

**Features:**
- Emits Rust source code
- Used for bootstrapping
- Enables debugging via Rust toolchain

**Use Cases:**
- Compiler bootstrapping
- Interop with Rust ecosystem
- Performance profiling

### 4.6.4 Categorical Backend {#spec-4.6.4}

✅ **IMPLEMENTED** (Week 8 - Iron Bridge)

**INVARIANT-4.6.4a (Phase Enforcement):** The categorical backend must reject any PCG not in Categorical phase or later.

**INVARIANT-4.6.4b (Combinator Completeness):** All supported Cat* variants must have Cranelift IR translations.

**Implementation:** `src/codegen/categorical_backend.rs`

**Purpose:** Compiles categorical PCG nodes (Cat* variants) directly to native x86-64 machine code via Cranelift JIT. This backend proves that category theory-based compilation is practical and performant.

**API:**
```rust
pub struct LcgBackend {
    // Cranelift JIT components
    builder: FunctionBuilderContext,
    module: JITModule,
}

// Week 8: NEW API (categorical PCG compilation)
pub fn compile_node(
    &mut self,
    pcg: &ProgramCausalGraph,
    node: NodeId,
) -> Result<fn(i64, i64) -> i64> {
    // Enforce phase discipline
    pcg.assert_min_phase(CompilerPhase::Categorical)?;

    // Compile to Cranelift IR
    let result = self.compile_pcg_node(&mut builder, pcg, node, env, arg)?;

    // Finalize and return function pointer
    Ok(self.module.get_finalized_function(func_id))
}

// Week 8: LEGACY API (backward compatibility)
#[deprecated(since = "Week 8", note = "Use compile_node instead")]
pub fn compile(&mut self, combinator: &Combinator) -> Result<fn(i64, i64) -> i64>
```

**Compilation Strategy:**

Each categorical combinator maps systematically to Cranelift IR:

| Combinator | Cranelift IR Strategy |
|------------|----------------------|
| **CatIdentity** | Direct parameter passthrough (`return arg`) |
| **CatCompose** | Sequential block compilation (`let tmp = g(x); f(tmp)`) |
| **CatFanout** | Arena allocation + two calls (`alloc_pair(f(x), g(x))`) |
| **CatFst / CatSnd** | Memory load with offset (`load(pair_ptr + 0/8)`) |
| **CatCase** | SSA control flow with sealed blocks (`br_table + merge`) |
| **CatSelect** | Conditional branch (`brif + phi`) |
| **CatPrimitive** | Direct FFI call (`call builtin_int_add`) |
| **CatConstant** | Arena allocation (`alloc_value(Int(42))`) |

**Performance:**
- **JIT Compile Time:** < 10ms for typical functions
- **Execution:** Native speed (no interpretation overhead)
- **Memory:** Arena-based allocation for heap values (Pair, Sum, etc.)

**Test Coverage:**
- `tests/categorical_backend.rs` - 13/13 tests passing
  - Basic operations (identity, constants, projections)
  - Arithmetic compositions
  - Complex fanout chains
  - Category theory structures (Unit, Pair)

**Trampoline Infrastructure:** ✅ **COMPLETE** (Phase 20.1)

The categorical backend now supports full higher-order function compilation through a universal trampoline registry:

**Implementation** (`src/codegen/trampoline_registry.rs` - 427 lines):
- **TrampolineRegistry:** Thread-safe RwLock-protected HashMap mapping NodeId → fn_ptr
- **O(1) Lookup:** Constant-time function dispatch via global registry
- **FFI Dispatch:** `loom_trampoline_dispatch(node_id, env, arg)` for CatCurry/CatEval
- **Fix Dispatch:** `loom_fix_eval(fix_closure, arg)` for recursive fixed points

**Three-Phase Compilation Pattern:**
```rust
// Phase 1: Declare all function signatures
for node in hof_dependencies {
    declare_signature(node);
}

// Phase 2: Define all function bodies
for node in hof_dependencies {
    define_body(node);
}

// Phase 3: Single finalization
module.finalize_definitions();
```

**Universal Wrapper Policy:**
Every higher-order dependency compiles to TWO functions:
1. **Internal function** - Original signature (efficient for direct calls)
2. **Wrapper function** - Uniform `(env: i64, arg: i64) -> i64` signature
   - Only wrappers registered in trampoline registry
   - Enables uniform dispatch via `loom_trampoline_dispatch`

**Memory Models:**
- **GraphClosure** (CatCurry): `[tag:5][node_id][env]` (24 bytes)
- **FixClosure** (CatFix): `[tag:6][morphism][self]` (24 bytes)

**Test Coverage:** 21/21 tests passing (100%)
- CatCurry: Partial application, nested closures
- CatUncurry: Inverse curry operations
- CatEval: Closure invocation, higher-order composition
- CatFix: Recursive fixed points (factorial, Fibonacci)

**Known Limitations:**
- **GC Integration:** Arena allocation is simple bump allocator, no garbage collection yet
- **Carrier System:** Currently untyped (i64 pointers), full carrier system integration pending

**Use Cases:**
- Compiling categorical PCG nodes to native code
- First-class function compilation (full support via trampolines)
- Higher-order function optimization research
- Validation of categorical compilation techniques

**Related Documentation:**
- See [Section 4.5.8 (Phase 7.5)](#phase-75-categorical-elaboration) for elaboration process
- See [docs/WEEK_8_IRON_BRIDGE_COMPLETE.md](../../WEEK_8_IRON_BRIDGE_COMPLETE.md) for architecture
- See [docs/CLOSURE_ARCHITECTURE_ANALYSIS.md](../../CLOSURE_ARCHITECTURE_ANALYSIS.md) for trampoline discussion

---

## Future Phases

**Phase 7.5 (Week 8 - ✅ COMPLETE):** Categorical Elaboration
- ✅ Bracket abstraction (Turner's algorithm)
- ✅ 15 categorical combinators (all fully implemented)
- ✅ CompilerPhase tracking
- ✅ categorical_backend.rs (Cranelift compilation)
- ✅ Trampoline infrastructure (Phase 20.1)

**Phase 8 (Planned):** Level 2 Strategist Optimization
- Matroid-based transform selection on categorical nodes
- Constant folding, dead code elimination
- Combinator fusion optimizations
- Tactical optimizations (no algorithm discovery)

**Phase 9 (SUPERSEDED):** ~~Level 1 Pathfinder Integration~~
- **Now:** LoomLab handles meta-algorithmic discovery (see `10_loomlab.md`)
- The Scientist role performs pattern-based algorithm synthesis
- Source-to-source optimization replaced by Void Layer morphism enumeration

**Phase 10 (Future):** Higher-Order Function Optimization
- Phase 20.2: Lazy JIT adapters (avoid wrapper overhead in direct-call contexts)
- Phase 20.3: Total Structural Collapse (specialization, inlining, fusion)
- Garbage collection integration
- Advanced closure optimization passes

