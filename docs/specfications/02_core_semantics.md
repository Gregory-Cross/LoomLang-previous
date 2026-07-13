// docs\specifications\02_core_semantics.md
## Navigation

**Previous:** [Introduction](01_introduction.md)
**Next:** [Structure & Relation](03_structure_relation.md)
**Up:** [README](README.md)

---

## Table of Contents

1. [The Unified `struc` Definition](#1-the-unified-struc-definition)
2. [Mathematical Primitives](#2-mathematical-primitives)
3. [Let Bindings and Lexical Scope](#3-let-bindings-and-lexical-scope)
4. [Function Definitions](#4-function-definitions)
5. [Conditionals](#5-conditionals)
6. [Pattern Matching](#6-pattern-matching)
7. [Match Desugaring Algorithm](#7-match-desugaring-algorithm)
8. [Recursion and TCO](#8-recursion-and-tco)
9. [Evaluation Model](#9-evaluation-model)

---

## 1. The Unified `struc` Definition {#spec-2.1}

The `struc` construct elegantly separates three concerns within one definition:

```loom
struc{Name, <ValueSpaceParams>, {
    // ZONE 1: Layout Block (Optional, Must be First)
    // Defines physical data representation
    layout{
        // Sum carrier variants
        Nil(),
        Cons(A, List<A>),

        // Product carrier fields
        x: Int,
        y: Int
    },

    // ZONE 2: Interface Block (Required, Middle)
    // Defines abstract operations and laws
    operation1(Param1, Param2, ReturnType),
    operation2(...),

    law{law_name, /* RTL formula */},

    // ZONE 3: Implementation Blocks (Optional, Must be Last)
    // Proves this structure satisfies external contracts
    impl{ContractName, {
        contract_op1: our_op1,
        contract_op2: our_op2
    }}
}}
```

### 1.1. Classification Rules {#spec-2.1.1}

The compiler's Classifier pass determines a structure's role:

1. **Pure Contract:** No `layout` block → Abstract algebraic specification (operations + laws)
2. **Pure Carrier:** Only `layout` block → Concrete data carrier with runtime representation
3. **Complete Structure:** All zones present → Carrier with algebraic properties and implementations

### 1.2. Formal Classification Rule {#spec-2.1.2}

**INVARIANT-2.1.2a (Field vs Operation Distinction):**
Within a `struc` body, any element that does not have an explicit return type via `->` is considered a field and belongs to the implicit layout.

This makes classification deterministic:

```loom
// Simple data structure - fields have no return arrow
struc{Point, {
    x: Int,      // Field (no ->)
    y: Int       // Field (no ->)
}}

// Simple interface - operations have return arrows
struc{Printable, {
    print(Self) -> String   // Operation (has ->)
}}

// Full power when needed
struc{List, <A>, {
    layout{Nil(), Cons(A, List<A>)},           // Explicit layout
    append(List<A>, List<A>) -> List<A>,       // Operation
    empty() -> List<A>,                         // Operation
    law{monoid_id, □(append(empty(), xs) ⇔ xs)}, // RTL verification
    impl{Monoid, {op: append, id: empty}}
}}
```

### 1.3. Compositional Algebra

**These are expansion rules for the PSG Construction phase.** The operators instruct the PSG builder how to combine structures from the MasterGraph:

```loom
// Union (+): Combines components
struc{Ring} = AbelianGroup + MultiplicativeMonoid + {distributivity_law}
// PSG builder: unions all operations and laws from both structures

// Difference (-): Removes components
struc{NonZeroInts} = Int - {zero_element}
// PSG builder: copies Int structure but excludes zero

// Conjunction (∧): Union ops, verify law compatibility
struc{OrderedMonoid} = conj{Monoid, Ordered}
// PSG builder: merges structures and verifies no law conflicts via RTL

// Disjunction (∨): Create sum type with both options
struc{FlexibleNumber} = disj{Rational, Real}
// PSG builder: creates a structure that can be either Rational or Real
```

---

## 2. Mathematical Primitives {#spec-2.2}

Loom's semantic foundation consists of carefully chosen mathematical primitives that form the bedrock of all abstractions.

### 2.1 The Four Atomic Components

**Operation** - A function that transforms values:
```loom
+(Int, Int) -> Int           // Binary operation
negate(Int) -> Int           // Unary operation
identity() -> A              // Nullary operation (Element)
```

**Relation** - A predicate that compares values:
```loom
<(Int, Int) -> Bool          // Binary relation
eq(A, A) -> Bool             // Equality relation
```

**Law** - A verifiable property expressed in RTL (nullary relation):
```loom
law{associativity, □(op(op(a,b),c) ⇔ op(a,op(b,c)))}
```

**Element** - A distinguished value (nullary operation):
```loom
zero() -> Int                // Identity for addition
empty() -> List<A>           // Identity for append
```

### 2.2 Matroid and Greedoid

**Matroid** - Foundation of optimal choice where greedy algorithms are provably optimal.

```
Matroid M = (E, I):
- Ground set E: All available elements
- Independent sets I: Subsets satisfying matroid axioms
- Key property: Greedy selection finds optimal solution in O(n log n)
```

**Greedoid** - Generalization where selection order matters (O(n³) complexity).

**Usage in Loom:**
- Matroid: Parallelization analysis, transformation conflict resolution
- Greedoid: Level 2 strategic optimization (transformation sequencing)

### 2.3 RTL (Relational Temporal Logic)

**Core Operators:**
```loom
□ φ     // Always φ (all reachable nodes)
◇ φ     // Eventually φ (at least one node)
○ φ     // Next φ (immediate successors)
```

**Path Specification:**
```loom
□[~>] φ   // Always along data flow paths
□[->] φ   // Always along causal paths
```

See [Compilation Pipeline](04_compilation_pipeline.md) for RTL verification details.

---

## 3. Core Language Constructs {#spec-2.3}

### 3.1 Function Definition {#spec-2.3.1}

```loom
fn{name, {param1, param2, ...}, body}

// Example: Factorial
fn{factorial, {n},
    if{builtin_int_eq{n, 0},
        1,
        builtin_int_mul{n, factorial{builtin_int_sub{n, 1}}}
    }
}
```

**Syntax:**
- `name`: Function identifier
- Parameters in `{}` (can be empty for nullary functions)
- Single expression as body

**Semantics:**
- Functions are first-class values
- Parameters are lexically scoped
- Recursive calls are allowed (TCO applies in tail position)

### 2.2. Law and Rewrite Rule Definitions {#spec-2.2.2}

**Laws** are pure mathematical truths expressed in RTL:

```loom
law{name, rtl_formula}

// Example: Associativity in RTL
law{assoc, □(op(op(a, b), c) ⇔ op(a, op(b, c)))}

// Example: Monoid identity
law{left_id, □(op(id, x) ⇔ x)}
```

**Rewrite Rules** apply laws to transform code with RTL verification:

```loom
rewrite{name,
    pattern: pattern_to_match,
    replace: replacement_pattern,
    invariant: rtl_formula_proving_equivalence
}

// Example: Apply functor fusion
rewrite{functor_fusion,
    pattern: map(f, map(g, ?xs)),
    replace: map(compose(f, g), ?xs),
    invariant: □(map(f, map(g, xs)) ⇔ map(compose(f,g), xs))
}
```

---

## 3. Let Bindings and Lexical Scope {#spec-2.3}

Let bindings introduce local names with lexical scoping:

```loom
let{name, value, body}

// Example
let{x, 42,
  let{y, builtin_int_add{x, 10},
    y}}  // Returns 52
```

### 3.1. Nested Bindings {#spec-2.3.1}

Bindings can be arbitrarily nested:

```loom
let{a, 1,
  let{b, 2,
    let{c, builtin_int_add{a, b},
      builtin_int_mul{c, 3}}}}  // (1 + 2) * 3 = 9
```

### 3.2. Shadowing Rules {#spec-2.3.2}

Inner bindings shadow outer bindings with the same name:

```loom
let{x, 1,
  let{x, 2,  // Shadows outer x
    x}}  // Returns 2
```

**Warning:** The compiler emits warnings for shadowing (Phase 16.5+):
```
Warning: Shadowing: x
  First defined at example.loom:1:5
  Shadowed at example.loom:2:7
```

### 3.3. Scope Resolution {#spec-2.3.3}

**INVARIANT-2.3.3a (Scope Resolution Order):**
Name resolution follows lexical scoping rules:

1. Check innermost scope first
2. Traverse outward through enclosing scopes
3. Check module-level definitions
4. Check imports
5. Check stdlib/builtins
6. Error if not found

**Implementation:** Phase 2 (Binding Resolution) - `src/pcg/phases/binding.rs`

---

## 4. Function Definitions {#spec-2.4}

Functions are defined using `fn{}` syntax:

```loom
fn{name, {params}, body}
```

### 4.1. Anonymous Functions (Lambdas) {#spec-2.4.1}

```loom
fn{_, {x}, builtin_int_add{x, 1}}  // Increment function
```

**Note:** Use `_` as name for anonymous functions.

### 4.2. Higher-Order Functions {#spec-2.4.2}

Functions can accept and return functions:

```loom
// map: (A -> B) -> List<A> -> List<B>
fn{map, {f, list},
  match{list,
    Nil{} => Nil{},
    Cons{h, t} => Cons{f{h}, map{f, t}}
  }}

// Usage
map{fn{_, {x}, builtin_int_mul{x, 2}}, my_list}
```

### 4.3. Currying and Partial Application

**Status:** ⏳ Not yet implemented

Future syntax:
```loom
fn{add, {x}, fn{_, {y}, builtin_int_add{x, y}}}

let{increment, add{1}, ...}  // Partial application
```

---

## 5. Conditionals {#spec-2.5}

Conditionals use `if{}` syntax:

```loom
if{condition, then_branch, else_branch}
```

### 5.1. Basic Conditionals

```loom
fn{abs, {x},
  if{builtin_int_lt{x, 0},
    builtin_int_neg{x},  // Then: negate
    x}}                  // Else: keep as-is
```

### 5.2. Nested Conditionals

```loom
fn{sign, {x},
  if{builtin_int_eq{x, 0},
    0,
    if{builtin_int_lt{x, 0},
      -1,
      1}}}
```

### 5.3. Conditional Evaluation {#spec-2.5.3}

**INVARIANT-2.5.3a (Short-Circuit Evaluation):**
Loom uses strict evaluation (not lazy):
- Condition is evaluated first
- Only one branch is evaluated based on condition result
- The other branch is never evaluated (short-circuit)

---

## 6. Pattern Matching {#spec-2.6}

Pattern matching in Loom uses structural decomposition:

```loom
match{value,
    pattern1 => action1,
    pattern2 => action2,
    _ => default_action
}
```

### 6.1. Constructor Patterns

```loom
// Patterns compile to graph traversals in the PCG
match{list,
    Nil{} => empty_result,
    Cons{head, tail} => process{head, tail}
}
```

### 6.2. Nested Patterns

```loom
match{pair,
    Pair{Some{x}, Some{y}} => builtin_int_add{x, y},
    Pair{Some{x}, None{}} => x,
    Pair{None{}, Some{y}} => y,
    Pair{None{}, None{}} => 0
}
```

### 6.3. Wildcard Patterns

```loom
match{option,
    Some{x} => x,
    _ => default_value  // Matches anything
}
```

### 6.4. Exhaustiveness Checking {#spec-2.6.4}

**INVARIANT-2.6.4a (Pattern Exhaustiveness):**
The compiler verifies that all constructors are covered:

```loom
match{option,
    Some{x} => x}
    // Error: Non-exhaustive patterns - missing None case
```

**Pattern Compilation:**
- Constructor patterns become edge-following operations
- Guards become RTL predicates
- Variable bindings create new node references
- Exhaustiveness is verified through PCG coverage analysis

---

## 7. Match Desugaring Algorithm {#spec-2.7}

**Status:** ✅ IMPLEMENTED (Phase 7 of compilation pipeline)

Match expressions are desugared into nested `if{}` and `let{}` expressions during compilation (Phase 7).

### 7.1. Desugaring Process {#spec-2.7.1}

**Input:** Match expression with constructor patterns

```loom
match{list,
    Nil{} => 0,
    Cons{h, t} => builtin_int_add{h, 1}
}
```

**Output:** Nested if/let cascade

```loom
let{tag, get_tag{list},
  if{builtin_int_eq{tag, 0},  // Nil tag = 0
    0,
    // Cons tag = 1
    let{h, get_field{list, 0},
      let{t, get_field{list, 1},
        builtin_int_add{h, 1}}}}}
```

### 7.2. Constructor Pattern Extraction

The desugarer queries the PSG to extract constructor information:

1. **Find Structure:** Look up the carrier of the matched value in PSG
2. **Extract Constructors:** Get all constructors and their field information
3. **Assign Tags:** Each constructor gets a unique tag (0-indexed)
4. **Generate Checks:** Create tag equality checks for each pattern

**Example PSG Entry:**

```rust
StructureNode {
    name: "List",
    value_space_params: ["A"],
    constructors: [
        Constructor { name: "Nil", tag: 0, fields: [] },
        Constructor { name: "Cons", tag: 1, fields: [("h", A), ("t", List<A>)] }
    ]
}
```

### 7.3. Field Extraction

For constructors with fields, the desugarer generates field access:

```loom
// Before
Cons{head, tail} => process{head, tail}

// After
let{head, get_field{value, 0},
  let{tail, get_field{value, 1},
    process{head, tail}}}
```

### 7.4. Wildcard Pattern Handling

Wildcard patterns (`_`) are placed last and catch all remaining cases:

```loom
// Before
match{option,
    Some{x} => x,
    _ => default}

// After
let{tag, get_tag{option},
  if{builtin_int_eq{tag, 1},  // Some tag = 1
    let{x, get_field{option, 0}, x},
    default}}  // Else branch for wildcard
```

### 7.5. Implementation Location {#spec-2.7.5}

- **Desugarer:** `src/compiler/match_desugar.rs` (33,966 lines as of Phase 16.5)
- **PSG Query:** Uses `PSGBuilder` to extract constructor information
- **Phase:** Phase 7 (after Monomorphization, before Codegen)

---

## 8. Recursion and TCO {#spec-2.8}

### 8.1. Recursive Functions {#spec-2.8.1}

Loom supports direct recursion:

```loom
fn{factorial, {n, acc},
  if{builtin_int_eq{n, 0},
    acc,
    factorial{builtin_int_sub{n, 1}, builtin_int_mul{acc, n}}}}
```

### 8.2. Tail Call Optimization (TCO) {#spec-2.8.2}

**Status:** ✅ IMPLEMENTED (Phase 5 of compilation pipeline)

Loom automatically detects and optimizes tail-recursive functions, converting recursive calls into loops.

**Detection:** Phase 5 (TCO Detector) - `src/pcg/phases/tco_detector.rs`

**INVARIANT-2.8.2a (Tail Position Definition):**
A function call is in **tail position** if it's the LAST operation before returning:

```loom
// Tail recursive (✅ optimized):
fn{factorial, {n, acc},
  if{builtin_int_eq{n, 0},
    acc,
    factorial{builtin_int_sub{n, 1}, builtin_int_mul{acc, n}}}}
    // ^^^^^^^^^^^^^ LAST operation - tail call!

// NOT tail recursive (❌ stack grows):
fn{bad_factorial, {n},
  if{builtin_int_eq{n, 0},
    1,
    builtin_int_mul{n, bad_factorial{builtin_int_sub{n, 1}}}}}
    // ^^^^^^^^^^^^^ NOT last operation (multiply happens after call)
```

**Codegen Strategy:**

Tail-recursive functions are compiled to loops instead of recursion:

```
// Before (Recursive)
function factorial(n, acc):
  if n == 0:
    return acc
  else:
    return factorial(n-1, acc*n)  // Stack frame created

// After (Loop)
function factorial(n, acc):
  loop:
    if n == 0:
      return acc
    else:
      n = n - 1       // Phi node
      acc = acc * n   // Phi node
      continue loop   // Jump to loop start
```

**Performance:** TCO detection adds ~341µs overhead but eliminates stack growth (O(1) space vs O(n)).

**See Also:** [Optimization: Tail Call Optimization](06_optimization.md#tail-call-optimization)

### 8.3. Mutual Recursion

**Status:** ⏳ NOT YET SUPPORTED

Future support planned for mutually recursive functions:

```loom
// Planned syntax
fn{even?, {n},
  if{builtin_int_eq{n, 0}, true, odd?{builtin_int_sub{n, 1}}}}

fn{odd?, {n},
  if{builtin_int_eq{n, 0}, false, even?{builtin_int_sub{n, 1}}}}
```

---

## 9. Evaluation Model {#spec-2.9}

### 9.1. Strict Evaluation {#spec-2.9.1}

**INVARIANT-2.9.1a (Strict Evaluation Semantics):**
Loom uses **strict (eager) evaluation**:
- Arguments are evaluated before function application
- Let bindings evaluate the value immediately
- No lazy evaluation or thunks

```loom
let{x, expensive_computation{},  // Evaluated immediately
  if{false, x, 0}}  // x computed even though unused
```

### 9.2. Evaluation Order {#spec-2.9.2}

**INVARIANT-2.9.2a (Left-to-Right Evaluation):**
Evaluation follows left-to-right order:

```loom
fn{test, {a, b, c},
  // Arguments evaluated left-to-right: a, then b, then c
  builtin_int_add{a, builtin_int_add{b, c}}}
```

### 9.3. Side Effects

**Status:** ✅ Controlled via IO monad (Phase 16.5)

Side effects are tracked and sequenced:

```loom
// Side effects must be wrapped in IO
fn{main, {},
  loom_print{"Hello, World!"}}  // Runtime primitive
```

**See Also:** [Runtime and FFI](05_runtime_and_ffi.md) for details on runtime primitives.

---

## Cross-References

- **Previous:** [Introduction](01_introduction.md) - Overview and syntax
- **Next:** [Structure & Relation](03_structure_relation.md) - The Two Foundations
- **See Also:**
  - [Compilation Pipeline](04_compilation_pipeline.md#phase-7-match-desugaring) - Match desugaring details
  - [Optimization](06_optimization.md#tail-call-optimization) - TCO implementation

---

## Status Notes

✅ **Fully Implemented:**
- Unified `struc` definition
- Mathematical primitives (Operation, Relation, Law, Element)
- Matroid/Greedoid structures
- Let bindings with lexical scope
- Function definitions (including higher-order)
- Conditionals (if/then/else)
- Pattern matching (match expressions)
- Match desugaring (Phase 7)
- Tail call optimization (Phase 5)
- Strict evaluation

⏳ **Planned (Language Features):**
- Mutual recursion support - General language feature, orthogonal to LoomLab
- Lazy evaluation (opt-in) - Could benefit LoomLab search spaces
- Currying and partial application - General language feature

// docs\specifications\03_structure_relation.md

## 1. The Two Foundations

Loom has exactly **two foundational concepts**:

1. **Structure** - A thing with carriers, relations, and laws
2. **Relation** - A subset of A × B (connection between things)

Note: "Operations" are just relations that are functional (right-unique) and total (left-total). A structure may contain general relations that are not operations.

Everything else is a specialization of these two.

### 1.1 Structure

A **Structure** is a mathematical object with:
- **Carriers** - The sets of values (Numbers, Lists, Points, etc.)
- **Relations** - Connections between values (includes operations as a special case)
- **Laws** - Properties that must hold

```loom
struc{Monoid, <A>, {
    op(A, A) -> A,          // operation
    id() -> A,              // element (nullary operation)
    law{assoc, ...},        // law
}}
```

### 1.2 Relation

A **Relation** is a subset of A × B. That's it.

```
Relation<A, B> = { (a, b) | some condition holds }
              ≅ A × B → Bool
              ≅ A → B → Bool  (curried)
```

**Everything is a relation:**

| Concept | What it is |
|---------|------------|
| **Relation** | Subset of A × B |
| **Function** | Relation that's right-unique and left-total |
| **Morphism** | Function that preserves structure |
| **Functor** | Morphism between categories |
| **NatTrans** | Morphism between functors |

### 1.3 The Hierarchy

```
Relation (A × B → Bool)
│
├── Any relation (partial, multi-valued)
│   Examples: "is related to", "borders", "knows"
│
├── Functional relation (right-unique: each a maps to ≤1 b)
│   = Partial Function
│   Examples: "biological father of", integer division
│
└── Functional + Total (right-unique + left-total)
    = Function (every a maps to exactly one b)
    │
    └── Structure-preserving function
        = Morphism (preserves the relevant structure)
        │
        ├── Functor (morphism in Cat)
        └── NatTrans (morphism in [C,D])
```

### 1.4 The Complete Picture

```
LOOM FOUNDATIONS
│
├── Structure (carriers + relations + laws)
│   ├── Monoid, Group, Ring, ... (with functional relations)
│   ├── PartialOrder, Equivalence, ... (with general relations)
│   ├── Category (two-carrier structure)
│   └── Any user-defined structure
│
└── Relation (subset of A × B)
    ├── Any relation (partial, multi-valued)
    ├── Function (right-unique + left-total relation)
    │   └── Morphism (structure-preserving function)
    │       ├── Functor (morphism in Cat)
    │       └── NatTrans (morphism in [C,D])
    └── Equivalence, Order, etc. (classified by properties)
```

**Two concepts. Everything else is specialization.**

Note: Structures CONTAIN relations (as members). Relations ARE NOT structures. The containment is: `Structure { relations: [Relation] }`.

---

## 2. Structure: Carriers, Contracts, Implementations

Loom's algebraic foundation is based on three distinct roles:

### 2.1 Carriers

**Carriers** are data types with runtime representation - sets with layout information.

```loom
// Simple carrier: product type
struc{Point, {
    x: Int,
    y: Int
}}

// Complex carrier: sum type
struc{Option, <A>, {
    layout{None{}, Some{value: A}}
}}
```

**Characteristics:**
- Have concrete memory layout
- Can be instantiated at runtime
- Define data structure
- Examples: `Int`, `List<A>`, `Option<A>`, `Point`

### 2.2 Contracts

**Contracts** are algebraic specifications - abstract operation signatures with laws, without layout.

```loom
struc{Eq, <A>, {
    eq(A, A) -> Bool,
    law{reflexive, □(eq(a, a))},
    law{symmetric, □(eq(a, b) ⇔ eq(b, a))}
}}

struc{Ord, <A>, {
    compare(A, A) -> Ordering,
    min(A, A) -> A,
    max(A, A) -> A,
    law{transitive, □(compare(a,b) = LT ∧ compare(b,c) = LT → compare(a,c) = LT)}
}}
```

**Characteristics:**
- No memory layout
- Define operations and laws
- Cannot be instantiated directly
- Examples: `Eq`, `Ord`, `Monoid`, `Functor`

### 2.3 Implementations

**Implementations** connect carriers to contracts with proof obligations.

```loom
impl{Ord<Int>, {
    compare: builtin_int_compare,
    min: int_min,
    max: int_max
}}
```

**Characteristics:**
- References both a carrier and a contract
- Maps contract operations to carrier operations
- Must satisfy all laws from the contract
- Examples: `Ord<Int>`, `Functor<Option>`, `Monoid<List>`

### 2.4 The Three-Role Model

```
Carrier (Data)  ←  Implementation (Proof)  →  Contract (Interface)
   ↓                      ↓                         ↓
Int, List<A>         Ord<Int>              Eq, Ord, Monoid
```

**Key Insight:** Implementations are stored separately from carriers, allowing multiple implementations of the same contract for the same carrier (e.g., `NatAddMonoid` and `NatMulMonoid` both implement `Monoid` for `Nat`).

### 2.5 Laws as Nullary Relations

Laws are Relation nodes with signature `() -> Bool`:

```loom
law{assoc, □(op(op(a,b),c) ⇔ op(a,op(b,c)))}
```

**Rationale:**
- Increases uniformity: laws and predicates are both relations
- Query API becomes self-documenting: `get_contract_laws()` filters by signature

### 2.6 Elements as Nullary Operations

Identity elements are Operation nodes with signature `() -> A`:

```loom
struc{Monoid, <A>, {
    mul(A, A) -> A,
    one() -> A,  // ← Nullary operation (identity element)
    law{left_id, □(mul(one(), x) ⇔ x)}
}}
```

---

## 3. Relation: The Universal Arrow

### 3.1 Heterogeneous Relations

**SPEC: Relations are A × B → Bool (heterogeneous by default)**

```loom
// General relation between two (possibly different) carriers
struc{Relation, <A, B>, {
    holds(A, B) -> Bool,
}}

// Endorelation is the special case A = B
alias Endorelation<A> = Relation<A, A>
```

### 3.2 Relation Algebra

```loom
// Converse: flip the relation
converse<A, B>: Relation<A, B> -> Relation<B, A>
// R˘(b, a) ⟺ R(a, b)

// Composition: chain relations
compose<A, B, C>: Relation<B, C> -> Relation<A, B> -> Relation<A, C>
// (S ∘ R)(a, c) ⟺ ∃b. R(a, b) ∧ S(b, c)

// These work for functions too (functions ARE relations)
```

### 3.3 Relations in Different Categories

The same pattern appears everywhere:

| Category | Objects | Morphisms (well-behaved relations) |
|----------|---------|-----------------------------------|
| **Set** | Sets (Numbers, etc.) | Functions |
| **Rel** | Sets | All relations (not just functions) |
| **Cat** | Categories | Functors |
| **[C,D]** | Functors C→D | Natural Transformations |
| **Mon** | Monoids | Monoid homomorphisms |
| **Grp** | Groups | Group homomorphisms |

**Key insight:** In **Set**, we restrict to functional relations. In **Rel**, we allow all relations. The objects are the same - what differs is which relations we permit as arrows.

---

## 4. Relation Properties

Properties classify relations by their behavior:

### 4.1 Basic Properties (Heterogeneous)

```loom
// Right-unique (functional): each input has at most one output
// ∀a b₁ b₂. R(a,b₁) ∧ R(a,b₂) → b₁ = b₂

// Left-total: every input has at least one output
// ∀a. ∃b. R(a,b)

// Function = right-unique + left-total

// Injective (left-unique): distinct inputs → distinct outputs
// Surjective (right-total): every output is reachable
```

### 4.2 Endorelation Properties (when A = B)

```loom
// Reflexive: ∀a. R(a,a)
// Symmetric: ∀a b. R(a,b) → R(b,a)
// Transitive: ∀a b c. R(a,b) ∧ R(b,c) → R(a,c)
// Antisymmetric: ∀a b. R(a,b) ∧ R(b,a) → a = b

// Equivalence = reflexive + symmetric + transitive
// Partial order = reflexive + antisymmetric + transitive
// Strict order = irreflexive + transitive
```

### 4.3 RelationProperties Bitflags

```rust
pub struct RelationProperties(u16);

impl RelationProperties {
    // Heterogeneous properties (any A × B)
    pub const FUNCTIONAL: Self   = Self(0b00000001);  // Right-unique
    pub const TOTAL: Self        = Self(0b00000010);  // Left-total
    pub const INJECTIVE: Self    = Self(0b00000100);  // Left-unique
    pub const SURJECTIVE: Self   = Self(0b00001000);  // Right-total

    // Endorelation properties (only when A = B)
    pub const REFLEXIVE: Self     = Self(0b00010000);
    pub const SYMMETRIC: Self     = Self(0b00100000);
    pub const TRANSITIVE: Self    = Self(0b01000000);
    pub const ANTISYMMETRIC: Self = Self(0b10000000);

    // Compound properties
    pub const FUNCTION: Self = Self(0b00000011);      // FUNCTIONAL | TOTAL
    pub const BIJECTION: Self = Self(0b00001111);     // FUNCTION | INJECTIVE | SURJECTIVE
    pub const EQUIVALENCE: Self = Self(0b01110000);   // REFLEXIVE | SYMMETRIC | TRANSITIVE
    pub const PARTIAL_ORDER: Self = Self(0b11010000); // REFLEXIVE | ANTISYMMETRIC | TRANSITIVE
}
```

### 4.4 Examples

| Relation | Properties | Category |
|----------|-----------|----------|
| Equality (=) | Equivalence | Any |
| Less than (<) | Strict order | Numbers |
| Subset (⊆) | Partial order | Sets |
| Divides | Partial order | Integers |
| "borders" | Symmetric | Countries/Oceans |
| "parent of" | None of the above | People |
| sqrt: ℕ → ℝ | Function | Numbers |

---

## 5. Value Space Parameters

### 5.1 Parametric Polymorphism

Loom supports parametric polymorphism via value space parameters:

```loom
// Generic list (A is a value space parameter)
struc{List, <A>, {
    layout{Nil{}, Cons{head: A, tail: List<A>}}
}}

// Generic function
fn{map, {f, list},
  match{list,
    Nil{} => Nil{},
    Cons{h, t} => Cons{f{h}, map{f, t}}
  }}
```

**Value Space Variables:**
- Written in angle brackets: `<A>`, `<A, B>`, `<K, V>`
- Represent unspecified value spaces (sets)
- Scoped to structure or function definition
- Can have constraints (planned): `<A: Ord>`

### 5.2 Higher-Kinded Value Spaces

**Status:** ⏳ Planned for Phase 18

```loom
struc{Functor, <F: * -> *>, {  // F is a value space constructor
    map(<A, B>, (A -> B), F<A>) -> F<B>,
    law{identity, □(map(id, fa) ⇔ fa)},
    law{composition, □(map(compose(f,g), fa) ⇔ map(f, map(g, fa)))}
}}
```

---

## 6. Instance Resolution

### 6.1 The Dual-Query Pattern

When the compiler encounters an operation (e.g., `eq{x, y}`):

1. **Check PSG first** (user-defined implementations)
2. **Fall back to MasterGraph** (built-in implementations)
3. **Never duplicate** - PSG references MG implementations by ID

```
User writes: eq{x, y}

Compiler query: "What implementation of Eq exists for the carrier of x?"
  → Check PSG.implementations for user-defined Eq instances
  → If not found, query MG.implementations index
  → Return: Eq<Int> from MasterGraph
  → Codegen: Call builtin_int_eq
```

### 6.2 Operation Mapping

Once an implementation is found, map contract operations to concrete operations:

```rust
ImplementationMapsOp {
    implementation: "Eq<Int>",
    contract_op: "eq",
    concrete_op: "builtin_int_eq"
}
```

---

## 7. Monomorphization and Layout

**Status:** ✅ IMPLEMENTED (Phase 6)

### 7.1 Value Space Parameter Substitution

**Before:**
```loom
fn{map, {f, list}, ...}  // Generic: A, B unknown
```

**After:**
```loom
fn{map_int_to_string, {f, list}, ...}
  // Concrete: A = Int, B = String
  // Layout: List<Int> = 16 bytes
```

### 7.2 Layout Computation

```rust
fn compute_layout(carrier: &Carrier) -> Layout {
    match carrier {
        Primitive(Int) => Layout { size: 8, align: 8 },
        Primitive(Bool) => Layout { size: 1, align: 1 },

        Product(fields) => {
            // Sum field sizes with alignment
        },

        Sum(variants) => {
            // Tag (8 bytes) + largest variant
        }
    }
}
```

**Examples:**

```loom
// Layout(Int) = 8 bytes
// Layout(Bool) = 1 byte
// Layout(Point{x: Int, y: Int}) = 16 bytes

// Layout(Option<Int>):
//   Tag: 8 bytes + Some: 8 bytes = 16 bytes
```

### 7.3 Recursive Carrier Detection

```loom
struc{List, <A>, {
    layout{Nil{}, Cons{head: A, tail: List<A>}}
}}
// is_recursive = true (Cons references List<A>)
```

Recursive carriers require indirection (heap allocation).

---

## 8. Affine vs Unrestricted

### 8.1 Affine Carriers (Use-Once)

Affine carriers can be used at most once:

```loom
fn{read_file, {path},
  let{handle, open{path},  // handle: FileHandle (affine)
    let{contents, read{handle},  // handle consumed here
      close{handle}}}}  // Error: handle already used!
```

**Properties:**
- Prevents use-after-move
- Prevents use-after-free
- Grounded in linear logic

### 8.2 Unrestricted Carriers (Use-Many)

Unrestricted carriers can be used multiple times:

```loom
let{x, 42,
  let{y, builtin_int_add{x, 1},  // x used
    builtin_int_mul{x, 2}}}  // x used again - OK!
```

**Examples:** `Int`, `Bool`, `Char`

Newer version:

// docs\specifications\02_core_semantics.md
## Navigation

**Previous:** [Introduction](01_introduction.md)
**Next:** [Structure & Relation](03_structure_relation.md)
**Up:** [README](README.md)

---

## Table of Contents

1. [The Unified `struc` Definition](#1-the-unified-struc-definition)
2. [Mathematical Primitives](#2-mathematical-primitives)
3. [Let Bindings and Lexical Scope](#3-let-bindings-and-lexical-scope)
4. [Function Definitions](#4-function-definitions)
5. [Conditionals](#5-conditionals)
6. [Pattern Matching](#6-pattern-matching)
7. [Match Desugaring Algorithm](#7-match-desugaring-algorithm)
8. [Recursion and TCO](#8-recursion-and-tco)
9. [Evaluation Model](#9-evaluation-model)

---

## 1. The Unified `struc` Definition {#spec-2.1}

The `struc` construct elegantly separates three concerns within one definition:

```loom
struc{Name, <ValueSpaceParams>, {
    // ZONE 1: Layout Block (Optional, Must be First)
    // Defines physical data representation
    layout{
        // Sum carrier variants
        Nil(),
        Cons(A, List<A>),

        // Product carrier fields
        x: Int,
        y: Int
    },

    // ZONE 2: Interface Block (Required, Middle)
    // Defines abstract operations and laws
    operation1(Param1, Param2, ReturnType),
    operation2(...),

    law{law_name, /* RTL formula */},

    // ZONE 3: Implementation Blocks (Optional, Must be Last)
    // Proves this structure satisfies external contracts
    impl{ContractName, {
        contract_op1: our_op1,
        contract_op2: our_op2
    }}
}}
```

### 1.1. Classification Rules {#spec-2.1.1}

The compiler's Classifier pass determines a structure's role:

1. **Pure Contract:** No `layout` block → Abstract algebraic specification (operations + laws)
2. **Pure Carrier:** Only `layout` block → Concrete data carrier with runtime representation
3. **Complete Structure:** All zones present → Carrier with algebraic properties and implementations

### 1.2. Formal Classification Rule {#spec-2.1.2}

**INVARIANT-2.1.2a (Field vs Operation Distinction):**
Within a `struc` body, any element that does not have an explicit return type via `->` is considered a field and belongs to the implicit layout.

This makes classification deterministic:

```loom
// Simple data structure - fields have no return arrow
struc{Point, {
    x: Int,      // Field (no ->)
    y: Int       // Field (no ->)
}}

// Simple interface - operations have return arrows
struc{Printable, {
    print(Self) -> String   // Operation (has ->)
}}

// Full power when needed
struc{List, <A>, {
    layout{Nil(), Cons(A, List<A>)},           // Explicit layout
    append(List<A>, List<A>) -> List<A>,       // Operation
    empty() -> List<A>,                         // Operation
    law{monoid_id, □(append(empty(), xs) ⇔ xs)}, // RTL verification
    impl{Monoid, {op: append, id: empty}}
}}
```

### 1.3. Compositional Algebra

**These are expansion rules for the PSG Construction phase.** The operators instruct the PSG builder how to combine structures from the MasterGraph:

```loom
// Union (+): Combines components
struc{Ring} = AbelianGroup + MultiplicativeMonoid + {distributivity_law}
// PSG builder: unions all operations and laws from both structures

// Difference (-): Removes components
struc{NonZeroInts} = Int - {zero_element}
// PSG builder: copies Int structure but excludes zero

// Conjunction (∧): Union ops, verify law compatibility
struc{OrderedMonoid} = conj{Monoid, Ordered}
// PSG builder: merges structures and verifies no law conflicts via RTL

// Disjunction (∨): Create sum type with both options
struc{FlexibleNumber} = disj{Rational, Real}
// PSG builder: creates a structure that can be either Rational or Real
```

---

## 2. Mathematical Primitives {#spec-2.2}

Loom's semantic foundation consists of carefully chosen mathematical primitives that form the bedrock of all abstractions.

### 2.1 The Four Atomic Components

**Operation** - A function that transforms values:
```loom
+(Int, Int) -> Int           // Binary operation
negate(Int) -> Int           // Unary operation
identity() -> A              // Nullary operation (Element)
```

**Relation** - A predicate that compares values:
```loom
<(Int, Int) -> Bool          // Binary relation
eq(A, A) -> Bool             // Equality relation
```

**Law** - A verifiable property expressed in RTL (nullary relation):
```loom
law{associativity, □(op(op(a,b),c) ⇔ op(a,op(b,c)))}
```

**Element** - A distinguished value (nullary operation):
```loom
zero() -> Int                // Identity for addition
empty() -> List<A>           // Identity for append
```

### 2.2 Matroid and Greedoid

**Matroid** - Foundation of optimal choice where greedy algorithms are provably optimal.

```
Matroid M = (E, I):
- Ground set E: All available elements
- Independent sets I: Subsets satisfying matroid axioms
- Key property: Greedy selection finds optimal solution in O(n log n)
```

**Greedoid** - Generalization where selection order matters (O(n³) complexity).

**Usage in Loom:**
- Matroid: Parallelization analysis, transformation conflict resolution
- Greedoid: Level 2 strategic optimization (transformation sequencing)

### 2.3 RTL (Relational Temporal Logic)

**Core Operators:**
```loom
□ φ     // Always φ (all reachable nodes)
◇ φ     // Eventually φ (at least one node)
○ φ     // Next φ (immediate successors)
```

**Path Specification:**
```loom
□[~>] φ   // Always along data flow paths
□[->] φ   // Always along causal paths
```

See [Compilation Pipeline](04_compilation_pipeline.md) for RTL verification details.

---

## 3. Core Language Constructs {#spec-2.3}

### 3.1 Function Definition {#spec-2.3.1}

```loom
fn{name, {param1, param2, ...}, body}

// Example: Factorial
fn{factorial, {n},
    if{builtin_int_eq{n, 0},
        1,
        builtin_int_mul{n, factorial{builtin_int_sub{n, 1}}}
    }
}
```

**Syntax:**
- `name`: Function identifier
- Parameters in `{}` (can be empty for nullary functions)
- Single expression as body

**Semantics:**
- Functions are first-class values
- Parameters are lexically scoped
- Recursive calls are allowed (TCO applies in tail position)

### 2.2. Law and Rewrite Rule Definitions {#spec-2.2.2}

**Laws** are pure mathematical truths expressed in RTL:

```loom
law{name, rtl_formula}

// Example: Associativity in RTL
law{assoc, □(op(op(a, b), c) ⇔ op(a, op(b, c)))}

// Example: Monoid identity
law{left_id, □(op(id, x) ⇔ x)}
```

**Rewrite Rules** apply laws to transform code with RTL verification:

```loom
rewrite{name,
    pattern: pattern_to_match,
    replace: replacement_pattern,
    invariant: rtl_formula_proving_equivalence
}

// Example: Apply functor fusion
rewrite{functor_fusion,
    pattern: map(f, map(g, ?xs)),
    replace: map(compose(f, g), ?xs),
    invariant: □(map(f, map(g, xs)) ⇔ map(compose(f,g), xs))
}
```

---

## 3. Let Bindings and Lexical Scope {#spec-2.3}

Let bindings introduce local names with lexical scoping:

```loom
let{name, value, body}

// Example
let{x, 42,
  let{y, builtin_int_add{x, 10},
    y}}  // Returns 52
```

### 3.1. Nested Bindings {#spec-2.3.1}

Bindings can be arbitrarily nested:

```loom
let{a, 1,
  let{b, 2,
    let{c, builtin_int_add{a, b},
      builtin_int_mul{c, 3}}}}  // (1 + 2) * 3 = 9
```

### 3.2. Shadowing Rules {#spec-2.3.2}

Inner bindings shadow outer bindings with the same name:

```loom
let{x, 1,
  let{x, 2,  // Shadows outer x
    x}}  // Returns 2
```

**Warning:** The compiler emits warnings for shadowing (Phase 16.5+):
```
Warning: Shadowing: x
  First defined at example.loom:1:5
  Shadowed at example.loom:2:7
```

### 3.3. Scope Resolution {#spec-2.3.3}

**INVARIANT-2.3.3a (Scope Resolution Order):**
Name resolution follows lexical scoping rules:

1. Check innermost scope first
2. Traverse outward through enclosing scopes
3. Check module-level definitions
4. Check imports
5. Check stdlib/builtins
6. Error if not found

**Implementation:** Phase 2 (Binding Resolution) - `src/pcg/phases/binding.rs`

---

## 4. Function Definitions {#spec-2.4}

Functions are defined using `fn{}` syntax:

```loom
fn{name, {params}, body}
```

### 4.1. Anonymous Functions (Lambdas) {#spec-2.4.1}

```loom
fn{_, {x}, builtin_int_add{x, 1}}  // Increment function
```

**Note:** Use `_` as name for anonymous functions.

### 4.2. Higher-Order Functions {#spec-2.4.2}

Functions can accept and return functions:

```loom
// map: (A -> B) -> List<A> -> List<B>
fn{map, {f, list},
  match{list,
    Nil{} => Nil{},
    Cons{h, t} => Cons{f{h}, map{f, t}}
  }}

// Usage
map{fn{_, {x}, builtin_int_mul{x, 2}}, my_list}
```

### 4.3. Currying and Partial Application

**Status:** ⏳ Not yet implemented

Future syntax:
```loom
fn{add, {x}, fn{_, {y}, builtin_int_add{x, y}}}

let{increment, add{1}, ...}  // Partial application
```

---

## 5. Conditionals {#spec-2.5}

Conditionals use `if{}` syntax:

```loom
if{condition, then_branch, else_branch}
```

### 5.1. Basic Conditionals

```loom
fn{abs, {x},
  if{builtin_int_lt{x, 0},
    builtin_int_neg{x},  // Then: negate
    x}}                  // Else: keep as-is
```

### 5.2. Nested Conditionals

```loom
fn{sign, {x},
  if{builtin_int_eq{x, 0},
    0,
    if{builtin_int_lt{x, 0},
      -1,
      1}}}
```

### 5.3. Conditional Evaluation {#spec-2.5.3}

**INVARIANT-2.5.3a (Short-Circuit Evaluation):**
Loom uses strict evaluation (not lazy):
- Condition is evaluated first
- Only one branch is evaluated based on condition result
- The other branch is never evaluated (short-circuit)

---

## 6. Pattern Matching {#spec-2.6}

Pattern matching in Loom uses structural decomposition:

```loom
match{value,
    pattern1 => action1,
    pattern2 => action2,
    _ => default_action
}
```

### 6.1. Constructor Patterns

```loom
// Patterns compile to graph traversals in the PCG
match{list,
    Nil{} => empty_result,
    Cons{head, tail} => process{head, tail}
}
```

### 6.2. Nested Patterns

```loom
match{pair,
    Pair{Some{x}, Some{y}} => builtin_int_add{x, y},
    Pair{Some{x}, None{}} => x,
    Pair{None{}, Some{y}} => y,
    Pair{None{}, None{}} => 0
}
```

### 6.3. Wildcard Patterns

```loom
match{option,
    Some{x} => x,
    _ => default_value  // Matches anything
}
```

### 6.4. Exhaustiveness Checking {#spec-2.6.4}

**INVARIANT-2.6.4a (Pattern Exhaustiveness):**
The compiler verifies that all constructors are covered:

```loom
match{option,
    Some{x} => x}
    // Error: Non-exhaustive patterns - missing None case
```

**Pattern Compilation:**
- Constructor patterns become edge-following operations
- Guards become RTL predicates
- Variable bindings create new node references
- Exhaustiveness is verified through PCG coverage analysis

---

## 7. Match Desugaring Algorithm {#spec-2.7}

**Status:** ✅ IMPLEMENTED (Phase 7 of compilation pipeline)

Match expressions are desugared into nested `if{}` and `let{}` expressions during compilation (Phase 7).

### 7.1. Desugaring Process {#spec-2.7.1}

**Input:** Match expression with constructor patterns

```loom
match{list,
    Nil{} => 0,
    Cons{h, t} => builtin_int_add{h, 1}
}
```

**Output:** Nested if/let cascade

```loom
let{tag, get_tag{list},
  if{builtin_int_eq{tag, 0},  // Nil tag = 0
    0,
    // Cons tag = 1
    let{h, get_field{list, 0},
      let{t, get_field{list, 1},
        builtin_int_add{h, 1}}}}}
```

### 7.2. Constructor Pattern Extraction

The desugarer queries the PSG to extract constructor information:

1. **Find Structure:** Look up the carrier of the matched value in PSG
2. **Extract Constructors:** Get all constructors and their field information
3. **Assign Tags:** Each constructor gets a unique tag (0-indexed)
4. **Generate Checks:** Create tag equality checks for each pattern

**Example PSG Entry:**

```rust
StructureNode {
    name: "List",
    value_space_params: ["A"],
    constructors: [
        Constructor { name: "Nil", tag: 0, fields: [] },
        Constructor { name: "Cons", tag: 1, fields: [("h", A), ("t", List<A>)] }
    ]
}
```

### 7.3. Field Extraction

For constructors with fields, the desugarer generates field access:

```loom
// Before
Cons{head, tail} => process{head, tail}

// After
let{head, get_field{value, 0},
  let{tail, get_field{value, 1},
    process{head, tail}}}
```

### 7.4. Wildcard Pattern Handling

Wildcard patterns (`_`) are placed last and catch all remaining cases:

```loom
// Before
match{option,
    Some{x} => x,
    _ => default}

// After
let{tag, get_tag{option},
  if{builtin_int_eq{tag, 1},  // Some tag = 1
    let{x, get_field{option, 0}, x},
    default}}  // Else branch for wildcard
```

### 7.5. Implementation Location {#spec-2.7.5}

- **Desugarer:** `src/compiler/match_desugar.rs` (33,966 lines as of Phase 16.5)
- **PSG Query:** Uses `PSGBuilder` to extract constructor information
- **Phase:** Phase 7 (after Monomorphization, before Codegen)

---

## 8. Recursion and TCO {#spec-2.8}

### 8.1. Recursive Functions {#spec-2.8.1}

Loom supports direct recursion:

```loom
fn{factorial, {n, acc},
  if{builtin_int_eq{n, 0},
    acc,
    factorial{builtin_int_sub{n, 1}, builtin_int_mul{acc, n}}}}
```

### 8.2. Tail Call Optimization (TCO) {#spec-2.8.2}

**Status:** ✅ IMPLEMENTED (Phase 5 of compilation pipeline)

Loom automatically detects and optimizes tail-recursive functions, converting recursive calls into loops.

**Detection:** Phase 5 (TCO Detector) - `src/pcg/phases/tco_detector.rs`

**INVARIANT-2.8.2a (Tail Position Definition):**
A function call is in **tail position** if it's the LAST operation before returning:

```loom
// Tail recursive (✅ optimized):
fn{factorial, {n, acc},
  if{builtin_int_eq{n, 0},
    acc,
    factorial{builtin_int_sub{n, 1}, builtin_int_mul{acc, n}}}}
    // ^^^^^^^^^^^^^ LAST operation - tail call!

// NOT tail recursive (❌ stack grows):
fn{bad_factorial, {n},
  if{builtin_int_eq{n, 0},
    1,
    builtin_int_mul{n, bad_factorial{builtin_int_sub{n, 1}}}}}
    // ^^^^^^^^^^^^^ NOT last operation (multiply happens after call)
```

**Codegen Strategy:**

Tail-recursive functions are compiled to loops instead of recursion:

```
// Before (Recursive)
function factorial(n, acc):
  if n == 0:
    return acc
  else:
    return factorial(n-1, acc*n)  // Stack frame created

// After (Loop)
function factorial(n, acc):
  loop:
    if n == 0:
      return acc
    else:
      n = n - 1       // Phi node
      acc = acc * n   // Phi node
      continue loop   // Jump to loop start
```

**Performance:** TCO detection adds ~341µs overhead but eliminates stack growth (O(1) space vs O(n)).

**See Also:** [Optimization: Tail Call Optimization](06_optimization.md#tail-call-optimization)

### 8.3. Mutual Recursion

**Status:** ⏳ NOT YET SUPPORTED

Future support planned for mutually recursive functions:

```loom
// Planned syntax
fn{even?, {n},
  if{builtin_int_eq{n, 0}, true, odd?{builtin_int_sub{n, 1}}}}

fn{odd?, {n},
  if{builtin_int_eq{n, 0}, false, even?{builtin_int_sub{n, 1}}}}
```

---

## 9. Evaluation Model {#spec-2.9}

### 9.1. Strict Evaluation {#spec-2.9.1}

**INVARIANT-2.9.1a (Strict Evaluation Semantics):**
Loom uses **strict (eager) evaluation**:
- Arguments are evaluated before function application
- Let bindings evaluate the value immediately
- No lazy evaluation or thunks

```loom
let{x, expensive_computation{},  // Evaluated immediately
  if{false, x, 0}}  // x computed even though unused
```

### 9.2. Evaluation Order {#spec-2.9.2}

**INVARIANT-2.9.2a (Left-to-Right Evaluation):**
Evaluation follows left-to-right order:

```loom
fn{test, {a, b, c},
  // Arguments evaluated left-to-right: a, then b, then c
  builtin_int_add{a, builtin_int_add{b, c}}}
```

### 9.3. Side Effects

**Status:** ✅ Controlled via IO monad (Phase 16.5)

Side effects are tracked and sequenced:

```loom
// Side effects must be wrapped in IO
fn{main, {},
  loom_print{"Hello, World!"}}  // Runtime primitive
```

**See Also:** [Runtime and FFI](05_runtime_and_ffi.md) for details on runtime primitives.

---

## Cross-References

- **Previous:** [Introduction](01_introduction.md) - Overview and syntax
- **Next:** [Structure & Relation](03_structure_relation.md) - The Two Foundations
- **See Also:**
  - [Compilation Pipeline](04_compilation_pipeline.md#phase-7-match-desugaring) - Match desugaring details
  - [Optimization](06_optimization.md#tail-call-optimization) - TCO implementation

---

## Status Notes

✅ **Fully Implemented:**
- Unified `struc` definition
- Mathematical primitives (Operation, Relation, Law, Element)
- Matroid/Greedoid structures
- Let bindings with lexical scope
- Function definitions (including higher-order)
- Conditionals (if/then/else)
- Pattern matching (match expressions)
- Match desugaring (Phase 7)
- Tail call optimization (Phase 5)
- Strict evaluation

⏳ **Planned (Language Features):**
- Mutual recursion support - General language feature, orthogonal to LoomLab
- Lazy evaluation (opt-in) - Could benefit LoomLab search spaces
- Currying and partial application - General language feature

