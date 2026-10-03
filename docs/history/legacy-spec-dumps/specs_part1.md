================================================================================
File: docs/specfications/02_core_semantics.md
================================================================================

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
Â  Â  // ZONE 1: Layout Block (Optional, Must be First)
Â  Â  // Defines physical data representation
Â  Â  layout{
Â  Â  Â  Â  // Sum carrier variants
Â  Â  Â  Â  Nil(),
Â  Â  Â  Â  Cons(A, List<A>),

Â  Â  Â  Â  // Product carrier fields
Â  Â  Â  Â  x: Int,
Â  Â  Â  Â  y: Int
Â  Â  },

Â  Â  // ZONE 2: Interface Block (Required, Middle)
Â  Â  // Defines abstract operations and laws
Â  Â  operation1(Param1, Param2, ReturnType),
Â  Â  operation2(...),

Â  Â  law{law_name, /* RTL formula */},

Â  Â  // ZONE 3: Implementation Blocks (Optional, Must be Last)
Â  Â  // Proves this structure satisfies external contracts
Â  Â  impl{ContractName, {
Â  Â  Â  Â  contract_op1: our_op1,
Â  Â  Â  Â  contract_op2: our_op2
Â  Â  }}
}}
```

### 1.1. Classification Rules {#spec-2.1.1}

The compiler's Classifier pass determines a structure's role:

1. **Pure Contract:** No `layout` block â†’ Abstract algebraic specification (operations + laws)
2. **Pure Carrier:** Only `layout` block â†’ Concrete data carrier with runtime representation
3. **Complete Structure:** All zones present â†’ Carrier with algebraic properties and implementations

### 1.2. Formal Classification Rule {#spec-2.1.2}

**INVARIANT-2.1.2a (Field vs Operation Distinction):**
Within a `struc` body, any element that does not have an explicit return type via `->` is considered a field and belongs to the implicit layout.

This makes classification deterministic:

```loom
// Simple data structure - fields have no return arrow
struc{Point, {
Â  Â  x: Int,Â  Â  Â  // Field (no ->)
Â  Â  y: IntÂ  Â  Â  Â // Field (no ->)
}}

// Simple interface - operations have return arrows
struc{Printable, {
Â  Â  print(Self) -> StringÂ  Â // Operation (has ->)
}}

// Full power when needed
struc{List, <A>, {
Â  Â  layout{Nil(), Cons(A, List<A>)},Â  Â  Â  Â  Â  Â // Explicit layout
Â  Â  append(List<A>, List<A>) -> List<A>,Â  Â  Â  Â // Operation
Â  Â  empty() -> List<A>,Â  Â  Â  Â  Â  Â  Â  Â  Â  Â  Â  Â  Â // Operation
Â  Â  law{monoid_id, â–¡(append(empty(), xs) â‡” xs)}, // RTL verification
Â  Â  impl{Monoid, {op: append, id: empty}}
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

// Conjunction (âˆ§): Union ops, verify law compatibility
struc{OrderedMonoid} = conj{Monoid, Ordered}
// PSG builder: merges structures and verifies no law conflicts via RTL

// Disjunction (âˆ¨): Create sum type with both options
struc{FlexibleNumber} = disj{Rational, Real}
// PSG builder: creates a structure that can be either Rational or Real
```

---

## 2. Mathematical Primitives {#spec-2.2}

Loom's semantic foundation consists of carefully chosen mathematical primitives that form the bedrock of all abstractions.

### 2.1 The Four Atomic Components

**Operation** - A function that transforms values:
```loom
+(Int, Int) -> IntÂ  Â  Â  Â  Â  Â // Binary operation
negate(Int) -> IntÂ  Â  Â  Â  Â  Â // Unary operation
identity() -> AÂ  Â  Â  Â  Â  Â  Â  // Nullary operation (Element)
```

**Relation** - A predicate that compares values:
```loom
<(Int, Int) -> BoolÂ  Â  Â  Â  Â  // Binary relation
eq(A, A) -> BoolÂ  Â  Â  Â  Â  Â  Â // Equality relation
```

**Law** - A verifiable property expressed in RTL (nullary relation):
```loom
law{associativity, â–¡(op(op(a,b),c) â‡” op(a,op(b,c)))}
```

**Element** - A distinguished value (nullary operation):
```loom
zero() -> IntÂ  Â  Â  Â  Â  Â  Â  Â  // Identity for addition
empty() -> List<A>Â  Â  Â  Â  Â  Â // Identity for append
```

### 2.2 Matroid and Greedoid

**Matroid** - Foundation of optimal choice where greedy algorithms are provably optimal.

```
Matroid M = (E, I):
- Ground set E: All available elements
- Independent sets I: Subsets satisfying matroid axioms
- Key property: Greedy selection finds optimal solution in O(n log n)
```

**Greedoid** - Generalization where selection order matters (O(nÂ³) complexity).

**Usage in Loom:**
- Matroid: Parallelization analysis, transformation conflict resolution
- Greedoid: Level 2 strategic optimization (transformation sequencing)

### 2.3 RTL (Relational Temporal Logic)

**Core Operators:**
```loom
â–¡ Ï†Â  Â  Â // Always Ï† (all reachable nodes)
â—‡ Ï†Â  Â  Â // Eventually Ï† (at least one node)
â—‹ Ï†Â  Â  Â // Next Ï† (immediate successors)
```

**Path Specification:**
```loom
â–¡[~>] Ï†Â  Â // Always along data flow paths
â–¡[->] Ï†Â  Â // Always along causal paths
```

See [Compilation Pipeline](04_compilation_pipeline.md) for RTL verification details.

---

## 3. Core Language Constructs {#spec-2.3}

### 3.1 Function Definition {#spec-2.3.1}

```loom
fn{name, {param1, param2, ...}, body}

// Example: Factorial
fn{factorial, {n},
Â  Â  if{builtin_int_eq{n, 0},
Â  Â  Â  Â  1,
Â  Â  Â  Â  builtin_int_mul{n, factorial{builtin_int_sub{n, 1}}}
Â  Â  }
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
law{assoc, â–¡(op(op(a, b), c) â‡” op(a, op(b, c)))}

// Example: Monoid identity
law{left_id, â–¡(op(id, x) â‡” x)}
```

**Rewrite Rules** apply laws to transform code with RTL verification:

```loom
rewrite{name,
Â  Â  pattern: pattern_to_match,
Â  Â  replace: replacement_pattern,
Â  Â  invariant: rtl_formula_proving_equivalence
}

// Example: Apply functor fusion
rewrite{functor_fusion,
Â  Â  pattern: map(f, map(g, ?xs)),
Â  Â  replace: map(compose(f, g), ?xs),
Â  Â  invariant: â–¡(map(f, map(g, xs)) â‡” map(compose(f,g), xs))
}
```

---

## 3. Let Bindings and Lexical Scope {#spec-2.3}

Let bindings introduce local names with lexical scoping:

```loom
let{name, value, body}

// Example
let{x, 42,
Â  let{y, builtin_int_add{x, 10},
Â  Â  y}}Â  // Returns 52
```

### 3.1. Nested Bindings {#spec-2.3.1}

Bindings can be arbitrarily nested:

```loom
let{a, 1,
Â  let{b, 2,
Â  Â  let{c, builtin_int_add{a, b},
Â  Â  Â  builtin_int_mul{c, 3}}}}Â  // (1 + 2) * 3 = 9
```

### 3.2. Shadowing Rules {#spec-2.3.2}

Inner bindings shadow outer bindings with the same name:

```loom
let{x, 1,
Â  let{x, 2,Â  // Shadows outer x
Â  Â  x}}Â  // Returns 2
```

**Warning:** The compiler emits warnings for shadowing (Phase 16.5+):
```
Warning: Shadowing: x
Â  First defined at example.loom:1:5
Â  Shadowed at example.loom:2:7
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
fn{_, {x}, builtin_int_add{x, 1}}Â  // Increment function
```

**Note:** Use `_` as name for anonymous functions.

### 4.2. Higher-Order Functions {#spec-2.4.2}

Functions can accept and return functions:

```loom
// map: (A -> B) -> List<A> -> List<B>
fn{map, {f, list},
Â  match{list,
Â  Â  Nil{} => Nil{},
Â  Â  Cons{h, t} => Cons{f{h}, map{f, t}}
Â  }}

// Usage
map{fn{_, {x}, builtin_int_mul{x, 2}}, my_list}
```

### 4.3. Currying and Partial Application

**Status:** â³ Not yet implemented

Future syntax:
```loom
fn{add, {x}, fn{_, {y}, builtin_int_add{x, y}}}

let{increment, add{1}, ...}Â  // Partial application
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
Â  if{builtin_int_lt{x, 0},
Â  Â  builtin_int_neg{x},Â  // Then: negate
Â  Â  x}}Â  Â  Â  Â  Â  Â  Â  Â  Â  // Else: keep as-is
```

### 5.2. Nested Conditionals

```loom
fn{sign, {x},
Â  if{builtin_int_eq{x, 0},
Â  Â  0,
Â  Â  if{builtin_int_lt{x, 0},
Â  Â  Â  -1,
Â  Â  Â  1}}}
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
Â  Â  pattern1 => action1,
Â  Â  pattern2 => action2,
Â  Â  _ => default_action
}
```

### 6.1. Constructor Patterns

```loom
// Patterns compile to graph traversals in the PCG
match{list,
Â  Â  Nil{} => empty_result,
Â  Â  Cons{head, tail} => process{head, tail}
}
```

### 6.2. Nested Patterns

```loom
match{pair,
Â  Â  Pair{Some{x}, Some{y}} => builtin_int_add{x, y},
Â  Â  Pair{Some{x}, None{}} => x,
Â  Â  Pair{None{}, Some{y}} => y,
Â  Â  Pair{None{}, None{}} => 0
}
```

### 6.3. Wildcard Patterns

```loom
match{option,
Â  Â  Some{x} => x,
Â  Â  _ => default_valueÂ  // Matches anything
}
```

### 6.4. Exhaustiveness Checking {#spec-2.6.4}

**INVARIANT-2.6.4a (Pattern Exhaustiveness):**
The compiler verifies that all constructors are covered:

```loom
match{option,
Â  Â  Some{x} => x}
Â  Â  // Error: Non-exhaustive patterns - missing None case
```

**Pattern Compilation:**
- Constructor patterns become edge-following operations
- Guards become RTL predicates
- Variable bindings create new node references
- Exhaustiveness is verified through PCG coverage analysis

---

## 7. Match Desugaring Algorithm {#spec-2.7}

**Status:** âœ… IMPLEMENTED (Phase 7 of compilation pipeline)

Match expressions are desugared into nested `if{}` and `let{}` expressions during compilation (Phase 7).

### 7.1. Desugaring Process {#spec-2.7.1}

**Input:** Match expression with constructor patterns

```loom
match{list,
Â  Â  Nil{} => 0,
Â  Â  Cons{h, t} => builtin_int_add{h, 1}
}
```

**Output:** Nested if/let cascade

```loom
let{tag, get_tag{list},
Â  if{builtin_int_eq{tag, 0},Â  // Nil tag = 0
Â  Â  0,
Â  Â  // Cons tag = 1
Â  Â  let{h, get_field{list, 0},
Â  Â  Â  let{t, get_field{list, 1},
Â  Â  Â  Â  builtin_int_add{h, 1}}}}}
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
Â  Â  name: "List",
Â  Â  value_space_params: ["A"],
Â  Â  constructors: [
Â  Â  Â  Â  Constructor { name: "Nil", tag: 0, fields: [] },
Â  Â  Â  Â  Constructor { name: "Cons", tag: 1, fields: [("h", A), ("t", List<A>)] }
Â  Â  ]
}
```

### 7.3. Field Extraction

For constructors with fields, the desugarer generates field access:

```loom
// Before
Cons{head, tail} => process{head, tail}

// After
let{head, get_field{value, 0},
Â  let{tail, get_field{value, 1},
Â  Â  process{head, tail}}}
```

### 7.4. Wildcard Pattern Handling

Wildcard patterns (`_`) are placed last and catch all remaining cases:

```loom
// Before
match{option,
Â  Â  Some{x} => x,
Â  Â  _ => default}

// After
let{tag, get_tag{option},
Â  if{builtin_int_eq{tag, 1},Â  // Some tag = 1
Â  Â  let{x, get_field{option, 0}, x},
Â  Â  default}}Â  // Else branch for wildcard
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
Â  if{builtin_int_eq{n, 0},
Â  Â  acc,
Â  Â  factorial{builtin_int_sub{n, 1}, builtin_int_mul{acc, n}}}}
```

### 8.2. Tail Call Optimization (TCO) {#spec-2.8.2}

**Status:** âœ… IMPLEMENTED (Phase 5 of compilation pipeline)

Loom automatically detects and optimizes tail-recursive functions, converting recursive calls into loops.

**Detection:** Phase 5 (TCO Detector) - `src/pcg/phases/tco_detector.rs`

**INVARIANT-2.8.2a (Tail Position Definition):**
A function call is in **tail position** if it's the LAST operation before returning:

```loom
// Tail recursive (âœ… optimized):
fn{factorial, {n, acc},
Â  if{builtin_int_eq{n, 0},
Â  Â  acc,
Â  Â  factorial{builtin_int_sub{n, 1}, builtin_int_mul{acc, n}}}}
Â  Â  // ^^^^^^^^^^^^^ LAST operation - tail call!

// NOT tail recursive (âŒ stack grows):
fn{bad_factorial, {n},
Â  if{builtin_int_eq{n, 0},
Â  Â  1,
Â  Â  builtin_int_mul{n, bad_factorial{builtin_int_sub{n, 1}}}}}
Â  Â  // ^^^^^^^^^^^^^ NOT last operation (multiply happens after call)
```

**Codegen Strategy:**

Tail-recursive functions are compiled to loops instead of recursion:

```
// Before (Recursive)
function factorial(n, acc):
Â  if n == 0:
Â  Â  return acc
Â  else:
Â  Â  return factorial(n-1, acc*n)Â  // Stack frame created

// After (Loop)
function factorial(n, acc):
Â  loop:
Â  Â  if n == 0:
Â  Â  Â  return acc
Â  Â  else:
Â  Â  Â  n = n - 1Â  Â  Â  Â // Phi node
Â  Â  Â  acc = acc * nÂ  Â // Phi node
Â  Â  Â  continue loopÂ  Â // Jump to loop start
```

**Performance:** TCO detection adds ~341Âµs overhead but eliminates stack growth (O(1) space vs O(n)).

**See Also:** [Optimization: Tail Call Optimization](06_optimization.md#tail-call-optimization)

### 8.3. Mutual Recursion

**Status:** â³ NOT YET SUPPORTED

Future support planned for mutually recursive functions:

```loom
// Planned syntax
fn{even?, {n},
Â  if{builtin_int_eq{n, 0}, true, odd?{builtin_int_sub{n, 1}}}}

fn{odd?, {n},
Â  if{builtin_int_eq{n, 0}, false, even?{builtin_int_sub{n, 1}}}}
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
let{x, expensive_computation{},Â  // Evaluated immediately
Â  if{false, x, 0}}Â  // x computed even though unused
```

### 9.2. Evaluation Order {#spec-2.9.2}

**INVARIANT-2.9.2a (Left-to-Right Evaluation):**
Evaluation follows left-to-right order:

```loom
fn{test, {a, b, c},
Â  // Arguments evaluated left-to-right: a, then b, then c
Â  builtin_int_add{a, builtin_int_add{b, c}}}
```

### 9.3. Side Effects

**Status:** âœ… Controlled via IO monad (Phase 16.5)

Side effects are tracked and sequenced:

```loom
// Side effects must be wrapped in IO
fn{main, {},
Â  loom_print{"Hello, World!"}}Â  // Runtime primitive
```

**See Also:** [Runtime and FFI](05_runtime_and_ffi.md) for details on runtime primitives.

---

## Cross-References

- **Previous:** [Introduction](01_introduction.md) - Overview and syntax
- **Next:** [Structure & Relation](03_structure_relation.md) - The Two Foundations
- **See Also:**
Â  - [Compilation Pipeline](04_compilation_pipeline.md#phase-7-match-desugaring) - Match desugaring details
Â  - [Optimization](06_optimization.md#tail-call-optimization) - TCO implementation

---

## Status Notes

âœ… **Fully Implemented:**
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

â³ **Planned (Language Features):**
- Mutual recursion support - General language feature, orthogonal to LoomLab
- Lazy evaluation (opt-in) - Could benefit LoomLab search spaces
- Currying and partial application - General language feature

// docs\specifications\03_structure_relation.md

## 1. The Two Foundations

Loom has exactly **two foundational concepts**:

1. **Structure** - A thing with carriers, relations, and laws
2. **Relation** - A subset of A Ã— B (connection between things)

Note: "Operations" are just relations that are functional (right-unique) and total (left-total). A structure may contain general relations that are not operations.

Everything else is a specialization of these two.

### 1.1 Structure

A **Structure** is a mathematical object with:
- **Carriers** - The sets of values (Numbers, Lists, Points, etc.)
- **Relations** - Connections between values (includes operations as a special case)
- **Laws** - Properties that must hold

```loom
struc{Monoid, <A>, {
Â  Â  op(A, A) -> A,Â  Â  Â  Â  Â  // operation
Â  Â  id() -> A,Â  Â  Â  Â  Â  Â  Â  // element (nullary operation)
Â  Â  law{assoc, ...},Â  Â  Â  Â  // law
}}
```

### 1.2 Relation

A **Relation** is a subset of A Ã— B. That's it.

```
Relation<A, B> = { (a, b) | some condition holds }
Â  Â  Â  Â  Â  Â  Â  â‰… A Ã— B â†’ Bool
Â  Â  Â  Â  Â  Â  Â  â‰… A â†’ B â†’ BoolÂ  (curried)
```

**Everything is a relation:**

| Concept | What it is |
|---------|------------|
| **Relation** | Subset of A Ã— B |
| **Function** | Relation that's right-unique and left-total |
| **Morphism** | Function that preserves structure |
| **Functor** | Morphism between categories |
| **NatTrans** | Morphism between functors |

### 1.3 The Hierarchy

```
Relation (A Ã— B â†’ Bool)
â”‚
â”œâ”€â”€ Any relation (partial, multi-valued)
â”‚Â  Â Examples: "is related to", "borders", "knows"
â”‚
â”œâ”€â”€ Functional relation (right-unique: each a maps to â‰¤1 b)
â”‚Â  Â = Partial Function
â”‚Â  Â Examples: "biological father of", integer division
â”‚
â””â”€â”€ Functional + Total (right-unique + left-total)
Â  Â  = Function (every a maps to exactly one b)
Â  Â  â”‚
Â  Â  â””â”€â”€ Structure-preserving function
Â  Â  Â  Â  = Morphism (preserves the relevant structure)
Â  Â  Â  Â  â”‚
Â  Â  Â  Â  â”œâ”€â”€ Functor (morphism in Cat)
Â  Â  Â  Â  â””â”€â”€ NatTrans (morphism in [C,D])
```

### 1.4 The Complete Picture

```
LOOM FOUNDATIONS
â”‚
â”œâ”€â”€ Structure (carriers + relations + laws)
â”‚Â  Â â”œâ”€â”€ Monoid, Group, Ring, ... (with functional relations)
â”‚Â  Â â”œâ”€â”€ PartialOrder, Equivalence, ... (with general relations)
â”‚Â  Â â”œâ”€â”€ Category (two-carrier structure)
â”‚Â  Â â””â”€â”€ Any user-defined structure
â”‚
â””â”€â”€ Relation (subset of A Ã— B)
Â  Â  â”œâ”€â”€ Any relation (partial, multi-valued)
Â  Â  â”œâ”€â”€ Function (right-unique + left-total relation)
Â  Â  â”‚Â  Â â””â”€â”€ Morphism (structure-preserving function)
Â  Â  â”‚Â  Â  Â  Â â”œâ”€â”€ Functor (morphism in Cat)
Â  Â  â”‚Â  Â  Â  Â â””â”€â”€ NatTrans (morphism in [C,D])
Â  Â  â””â”€â”€ Equivalence, Order, etc. (classified by properties)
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
Â  Â  x: Int,
Â  Â  y: Int
}}

// Complex carrier: sum type
struc{Option, <A>, {
Â  Â  layout{None{}, Some{value: A}}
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
Â  Â  eq(A, A) -> Bool,
Â  Â  law{reflexive, â–¡(eq(a, a))},
Â  Â  law{symmetric, â–¡(eq(a, b) â‡” eq(b, a))}
}}

struc{Ord, <A>, {
Â  Â  compare(A, A) -> Ordering,
Â  Â  min(A, A) -> A,
Â  Â  max(A, A) -> A,
Â  Â  law{transitive, â–¡(compare(a,b) = LT âˆ§ compare(b,c) = LT â†’ compare(a,c) = LT)}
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
Â  Â  compare: builtin_int_compare,
Â  Â  min: int_min,
Â  Â  max: int_max
}}
```

**Characteristics:**
- References both a carrier and a contract
- Maps contract operations to carrier operations
- Must satisfy all laws from the contract
- Examples: `Ord<Int>`, `Functor<Option>`, `Monoid<List>`

### 2.4 The Three-Role Model

```
Carrier (Data)Â  â†Â  Implementation (Proof)Â  â†’Â  Contract (Interface)
Â  Â â†“Â  Â  Â  Â  Â  Â  Â  Â  Â  Â  Â  â†“Â  Â  Â  Â  Â  Â  Â  Â  Â  Â  Â  Â  Â â†“
Int, List<A>Â  Â  Â  Â  Â Ord<Int>Â  Â  Â  Â  Â  Â  Â  Eq, Ord, Monoid
```

**Key Insight:** Implementations are stored separately from carriers, allowing multiple implementations of the same contract for the same carrier (e.g., `NatAddMonoid` and `NatMulMonoid` both implement `Monoid` for `Nat`).

### 2.5 Laws as Nullary Relations

Laws are Relation nodes with signature `() -> Bool`:

```loom
law{assoc, â–¡(op(op(a,b),c) â‡” op(a,op(b,c)))}
```

**Rationale:**
- Increases uniformity: laws and predicates are both relations
- Query API becomes self-documenting: `get_contract_laws()` filters by signature

### 2.6 Elements as Nullary Operations

Identity elements are Operation nodes with signature `() -> A`:

```loom
struc{Monoid, <A>, {
Â  Â  mul(A, A) -> A,
Â  Â  one() -> A,Â  // â† Nullary operation (identity element)
Â  Â  law{left_id, â–¡(mul(one(), x) â‡” x)}
}}
```

---

## 3. Relation: The Universal Arrow

### 3.1 Heterogeneous Relations

**SPEC: Relations are A Ã— B â†’ Bool (heterogeneous by default)**

```loom
// General relation between two (possibly different) carriers
struc{Relation, <A, B>, {
Â  Â  holds(A, B) -> Bool,
}}

// Endorelation is the special case A = B
alias Endorelation<A> = Relation<A, A>
```

### 3.2 Relation Algebra

```loom
// Converse: flip the relation
converse<A, B>: Relation<A, B> -> Relation<B, A>
// RË˜(b, a) âŸº R(a, b)

// Composition: chain relations
compose<A, B, C>: Relation<B, C> -> Relation<A, B> -> Relation<A, C>
// (S âˆ˜ R)(a, c) âŸº âˆƒb. R(a, b) âˆ§ S(b, c)

// These work for functions too (functions ARE relations)
```

### 3.3 Relations in Different Categories

The same pattern appears everywhere:

| Category | Objects | Morphisms (well-behaved relations) |
|----------|---------|-----------------------------------|
| **Set** | Sets (Numbers, etc.) | Functions |
| **Rel** | Sets | All relations (not just functions) |
| **Cat** | Categories | Functors |
| **[C,D]** | Functors Câ†’D | Natural Transformations |
| **Mon** | Monoids | Monoid homomorphisms |
| **Grp** | Groups | Group homomorphisms |

**Key insight:** In **Set**, we restrict to functional relations. In **Rel**, we allow all relations. The objects are the same - what differs is which relations we permit as arrows.

---

## 4. Relation Properties

Properties classify relations by their behavior:

### 4.1 Basic Properties (Heterogeneous)

```loom
// Right-unique (functional): each input has at most one output
// âˆ€a bâ‚ bâ‚‚. R(a,bâ‚) âˆ§ R(a,bâ‚‚) â†’ bâ‚ = bâ‚‚

// Left-total: every input has at least one output
// âˆ€a. âˆƒb. R(a,b)

// Function = right-unique + left-total

// Injective (left-unique): distinct inputs â†’ distinct outputs
// Surjective (right-total): every output is reachable
```

### 4.2 Endorelation Properties (when A = B)

```loom
// Reflexive: âˆ€a. R(a,a)
// Symmetric: âˆ€a b. R(a,b) â†’ R(b,a)
// Transitive: âˆ€a b c. R(a,b) âˆ§ R(b,c) â†’ R(a,c)
// Antisymmetric: âˆ€a b. R(a,b) âˆ§ R(b,a) â†’ a = b

// Equivalence = reflexive + symmetric + transitive
// Partial order = reflexive + antisymmetric + transitive
// Strict order = irreflexive + transitive
```

### 4.3 RelationProperties Bitflags

```rust
pub struct RelationProperties(u16);

impl RelationProperties {
Â  Â  // Heterogeneous properties (any A Ã— B)
Â  Â  pub const FUNCTIONAL: SelfÂ  Â = Self(0b00000001);Â  // Right-unique
Â  Â  pub const TOTAL: SelfÂ  Â  Â  Â  = Self(0b00000010);Â  // Left-total
Â  Â  pub const INJECTIVE: SelfÂ  Â  = Self(0b00000100);Â  // Left-unique
Â  Â  pub const SURJECTIVE: SelfÂ  Â = Self(0b00001000);Â  // Right-total

Â  Â  // Endorelation properties (only when A = B)
Â  Â  pub const REFLEXIVE: SelfÂ  Â  Â = Self(0b00010000);
Â  Â  pub const SYMMETRIC: SelfÂ  Â  Â = Self(0b00100000);
Â  Â  pub const TRANSITIVE: SelfÂ  Â  = Self(0b01000000);
Â  Â  pub const ANTISYMMETRIC: Self = Self(0b10000000);

Â  Â  // Compound properties
Â  Â  pub const FUNCTION: Self = Self(0b00000011);Â  Â  Â  // FUNCTIONAL | TOTAL
Â  Â  pub const BIJECTION: Self = Self(0b00001111);Â  Â  Â // FUNCTION | INJECTIVE | SURJECTIVE
Â  Â  pub const EQUIVALENCE: Self = Self(0b01110000);Â  Â // REFLEXIVE | SYMMETRIC | TRANSITIVE
Â  Â  pub const PARTIAL_ORDER: Self = Self(0b11010000); // REFLEXIVE | ANTISYMMETRIC | TRANSITIVE
}
```

### 4.4 Examples

| Relation | Properties | Category |
|----------|-----------|----------|
| Equality (=) | Equivalence | Any |
| Less than (<) | Strict order | Numbers |
| Subset (âŠ†) | Partial order | Sets |
| Divides | Partial order | Integers |
| "borders" | Symmetric | Countries/Oceans |
| "parent of" | None of the above | People |
| sqrt: â„• â†’ â„ | Function | Numbers |

---

## 5. Value Space Parameters

### 5.1 Parametric Polymorphism

Loom supports parametric polymorphism via value space parameters:

```loom
// Generic list (A is a value space parameter)
struc{List, <A>, {
Â  Â  layout{Nil{}, Cons{head: A, tail: List<A>}}
}}

// Generic function
fn{map, {f, list},
Â  match{list,
Â  Â  Nil{} => Nil{},
Â  Â  Cons{h, t} => Cons{f{h}, map{f, t}}
Â  }}
```

**Value Space Variables:**
- Written in angle brackets: `<A>`, `<A, B>`, `<K, V>`
- Represent unspecified value spaces (sets)
- Scoped to structure or function definition
- Can have constraints (planned): `<A: Ord>`

### 5.2 Higher-Kinded Value Spaces

**Status:** â³ Planned for Phase 18

```loom
struc{Functor, <F: * -> *>, {Â  // F is a value space constructor
Â  Â  map(<A, B>, (A -> B), F<A>) -> F<B>,
Â  Â  law{identity, â–¡(map(id, fa) â‡” fa)},
Â  Â  law{composition, â–¡(map(compose(f,g), fa) â‡” map(f, map(g, fa)))}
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
Â  â†’ Check PSG.implementations for user-defined Eq instances
Â  â†’ If not found, query MG.implementations index
Â  â†’ Return: Eq<Int> from MasterGraph
Â  â†’ Codegen: Call builtin_int_eq
```

### 6.2 Operation Mapping

Once an implementation is found, map contract operations to concrete operations:

```rust
ImplementationMapsOp {
Â  Â  implementation: "Eq<Int>",
Â  Â  contract_op: "eq",
Â  Â  concrete_op: "builtin_int_eq"
}
```

---

## 7. Monomorphization and Layout

**Status:** âœ… IMPLEMENTED (Phase 6)

### 7.1 Value Space Parameter Substitution

**Before:**
```loom
fn{map, {f, list}, ...}Â  // Generic: A, B unknown
```

**After:**
```loom
fn{map_int_to_string, {f, list}, ...}
Â  // Concrete: A = Int, B = String
Â  // Layout: List<Int> = 16 bytes
```

### 7.2 Layout Computation

```rust
fn compute_layout(carrier: &Carrier) -> Layout {
Â  Â  match carrier {
Â  Â  Â  Â  Primitive(Int) => Layout { size: 8, align: 8 },
Â  Â  Â  Â  Primitive(Bool) => Layout { size: 1, align: 1 },

Â  Â  Â  Â  Product(fields) => {
Â  Â  Â  Â  Â  Â  // Sum field sizes with alignment
Â  Â  Â  Â  },

Â  Â  Â  Â  Sum(variants) => {
Â  Â  Â  Â  Â  Â  // Tag (8 bytes) + largest variant
Â  Â  Â  Â  }
Â  Â  }
}
```

**Examples:**

```loom
// Layout(Int) = 8 bytes
// Layout(Bool) = 1 byte
// Layout(Point{x: Int, y: Int}) = 16 bytes

// Layout(Option<Int>):
//Â  Â Tag: 8 bytes + Some: 8 bytes = 16 bytes
```

### 7.3 Recursive Carrier Detection

```loom
struc{List, <A>, {
Â  Â  layout{Nil{}, Cons{head: A, tail: List<A>}}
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
Â  let{handle, open{path},Â  // handle: FileHandle (affine)
Â  Â  let{contents, read{handle},Â  // handle consumed here
Â  Â  Â  close{handle}}}}Â  // Error: handle already used!
```

**Properties:**
- Prevents use-after-move
- Prevents use-after-free
- Grounded in linear logic

### 8.2 Unrestricted Carriers (Use-Many)

Unrestricted carriers can be used multiple times:

```loom
let{x, 42,
Â  let{y, builtin_int_add{x, 1},Â  // x used
Â  Â  builtin_int_mul{x, 2}}}Â  // x used again - OK!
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

1. **Pure Contract:** No `layout` block â†’ Abstract algebraic specification (operations + laws)
2. **Pure Carrier:** Only `layout` block â†’ Concrete data carrier with runtime representation
3. **Complete Structure:** All zones present â†’ Carrier with algebraic properties and implementations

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
    law{monoid_id, â–¡(append(empty(), xs) â‡” xs)}, // RTL verification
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

// Conjunction (âˆ§): Union ops, verify law compatibility
struc{OrderedMonoid} = conj{Monoid, Ordered}
// PSG builder: merges structures and verifies no law conflicts via RTL

// Disjunction (âˆ¨): Create sum type with both options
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
law{associativity, â–¡(op(op(a,b),c) â‡” op(a,op(b,c)))}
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

**Greedoid** - Generalization where selection order matters (O(nÂ³) complexity).

**Usage in Loom:**
- Matroid: Parallelization analysis, transformation conflict resolution
- Greedoid: Level 2 strategic optimization (transformation sequencing)

### 2.3 RTL (Relational Temporal Logic)

**Core Operators:**
```loom
â–¡ Ï†     // Always Ï† (all reachable nodes)
â—‡ Ï†     // Eventually Ï† (at least one node)
â—‹ Ï†     // Next Ï† (immediate successors)
```

**Path Specification:**
```loom
â–¡[~>] Ï†   // Always along data flow paths
â–¡[->] Ï†   // Always along causal paths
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
law{assoc, â–¡(op(op(a, b), c) â‡” op(a, op(b, c)))}

// Example: Monoid identity
law{left_id, â–¡(op(id, x) â‡” x)}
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
    invariant: â–¡(map(f, map(g, xs)) â‡” map(compose(f,g), xs))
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

**Status:** â³ Not yet implemented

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

**Status:** âœ… IMPLEMENTED (Phase 7 of compilation pipeline)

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

**Status:** âœ… IMPLEMENTED (Phase 5 of compilation pipeline)

Loom automatically detects and optimizes tail-recursive functions, converting recursive calls into loops.

**Detection:** Phase 5 (TCO Detector) - `src/pcg/phases/tco_detector.rs`

**INVARIANT-2.8.2a (Tail Position Definition):**
A function call is in **tail position** if it's the LAST operation before returning:

```loom
// Tail recursive (âœ… optimized):
fn{factorial, {n, acc},
  if{builtin_int_eq{n, 0},
    acc,
    factorial{builtin_int_sub{n, 1}, builtin_int_mul{acc, n}}}}
    // ^^^^^^^^^^^^^ LAST operation - tail call!

// NOT tail recursive (âŒ stack grows):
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

**Performance:** TCO detection adds ~341Âµs overhead but eliminates stack growth (O(1) space vs O(n)).

**See Also:** [Optimization: Tail Call Optimization](06_optimization.md#tail-call-optimization)

### 8.3. Mutual Recursion

**Status:** â³ NOT YET SUPPORTED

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

**Status:** âœ… Controlled via IO monad (Phase 16.5)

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

âœ… **Fully Implemented:**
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

â³ **Planned (Language Features):**
- Mutual recursion support - General language feature, orthogonal to LoomLab
- Lazy evaluation (opt-in) - Could benefit LoomLab search spaces
- Currying and partial application - General language feature





================================================================================
File: docs/specfications/03_structure_relation.md
================================================================================

// docs\specifications\03_structure_relation.md

## 1. The Two Foundations

Loom has exactly **two foundational concepts**:

1. **Structure** - A thing with carriers, relations, and laws
2. **Relation** - A subset of A Ã— B (connection between things)

Note: "Operations" are just relations that are functional (right-unique) and total (left-total). A structure may contain general relations that are not operations.

Everything else is a specialization of these two.

### 1.1 Structure

A **Structure** is a mathematical object with:
- **Carriers** - The sets of values (Numbers, Lists, Points, etc.)
- **Relations** - Connections between values (includes operations as a special case)
- **Laws** - Properties that must hold

```loom
struc{Monoid, <A>, {
    op(A, A) -> A,          // operation
    id() -> A,              // element (nullary operation)
    law{assoc, ...},        // law
}}
```

### 1.2 Relation

A **Relation** is a subset of A Ã— B. That's it.

```
Relation<A, B> = { (a, b) | some condition holds }
              â‰… A Ã— B â†’ Bool
              â‰… A â†’ B â†’ Bool  (curried)
```

**Everything is a relation:**

| Concept | What it is |
|---------|------------|
| **Relation** | Subset of A Ã— B |
| **Function** | Relation that's right-unique and left-total |
| **Morphism** | Function that preserves structure |
| **Functor** | Morphism between categories |
| **NatTrans** | Morphism between functors |

### 1.3 The Hierarchy

```
Relation (A Ã— B â†’ Bool)
â”‚
â”œâ”€â”€ Any relation (partial, multi-valued)
â”‚   Examples: "is related to", "borders", "knows"
â”‚
â”œâ”€â”€ Functional relation (right-unique: each a maps to â‰¤1 b)
â”‚   = Partial Function
â”‚   Examples: "biological father of", integer division
â”‚
â””â”€â”€ Functional + Total (right-unique + left-total)
    = Function (every a maps to exactly one b)
    â”‚
    â””â”€â”€ Structure-preserving function
        = Morphism (preserves the relevant structure)
        â”‚
        â”œâ”€â”€ Functor (morphism in Cat)
        â””â”€â”€ NatTrans (morphism in [C,D])
```

### 1.4 The Complete Picture

```
LOOM FOUNDATIONS
â”‚
â”œâ”€â”€ Structure (carriers + relations + laws)
â”‚   â”œâ”€â”€ Monoid, Group, Ring, ... (with functional relations)
â”‚   â”œâ”€â”€ PartialOrder, Equivalence, ... (with general relations)
â”‚   â”œâ”€â”€ Category (two-carrier structure)
â”‚   â””â”€â”€ Any user-defined structure
â”‚
â””â”€â”€ Relation (subset of A Ã— B)
    â”œâ”€â”€ Any relation (partial, multi-valued)
    â”œâ”€â”€ Function (right-unique + left-total relation)
    â”‚   â””â”€â”€ Morphism (structure-preserving function)
    â”‚       â”œâ”€â”€ Functor (morphism in Cat)
    â”‚       â””â”€â”€ NatTrans (morphism in [C,D])
    â””â”€â”€ Equivalence, Order, etc. (classified by properties)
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
    law{reflexive, â–¡(eq(a, a))},
    law{symmetric, â–¡(eq(a, b) â‡” eq(b, a))}
}}

struc{Ord, <A>, {
    compare(A, A) -> Ordering,
    min(A, A) -> A,
    max(A, A) -> A,
    law{transitive, â–¡(compare(a,b) = LT âˆ§ compare(b,c) = LT â†’ compare(a,c) = LT)}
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
Carrier (Data)  â†  Implementation (Proof)  â†’  Contract (Interface)
   â†“                      â†“                         â†“
Int, List<A>         Ord<Int>              Eq, Ord, Monoid
```

**Key Insight:** Implementations are stored separately from carriers, allowing multiple implementations of the same contract for the same carrier (e.g., `NatAddMonoid` and `NatMulMonoid` both implement `Monoid` for `Nat`).

### 2.5 Laws as Nullary Relations

Laws are Relation nodes with signature `() -> Bool`:

```loom
law{assoc, â–¡(op(op(a,b),c) â‡” op(a,op(b,c)))}
```

**Rationale:**
- Increases uniformity: laws and predicates are both relations
- Query API becomes self-documenting: `get_contract_laws()` filters by signature

### 2.6 Elements as Nullary Operations

Identity elements are Operation nodes with signature `() -> A`:

```loom
struc{Monoid, <A>, {
    mul(A, A) -> A,
    one() -> A,  // â† Nullary operation (identity element)
    law{left_id, â–¡(mul(one(), x) â‡” x)}
}}
```

---

## 3. Relation: The Universal Arrow

### 3.1 Heterogeneous Relations

**SPEC: Relations are A Ã— B â†’ Bool (heterogeneous by default)**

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
// RË˜(b, a) âŸº R(a, b)

// Composition: chain relations
compose<A, B, C>: Relation<B, C> -> Relation<A, B> -> Relation<A, C>
// (S âˆ˜ R)(a, c) âŸº âˆƒb. R(a, b) âˆ§ S(b, c)

// These work for functions too (functions ARE relations)
```

### 3.3 Relations in Different Categories

The same pattern appears everywhere:

| Category | Objects | Morphisms (well-behaved relations) |
|----------|---------|-----------------------------------|
| **Set** | Sets (Numbers, etc.) | Functions |
| **Rel** | Sets | All relations (not just functions) |
| **Cat** | Categories | Functors |
| **[C,D]** | Functors Câ†’D | Natural Transformations |
| **Mon** | Monoids | Monoid homomorphisms |
| **Grp** | Groups | Group homomorphisms |

**Key insight:** In **Set**, we restrict to functional relations. In **Rel**, we allow all relations. The objects are the same - what differs is which relations we permit as arrows.

---

## 4. Relation Properties

Properties classify relations by their behavior:

### 4.1 Basic Properties (Heterogeneous)

```loom
// Right-unique (functional): each input has at most one output
// âˆ€a bâ‚ bâ‚‚. R(a,bâ‚) âˆ§ R(a,bâ‚‚) â†’ bâ‚ = bâ‚‚

// Left-total: every input has at least one output
// âˆ€a. âˆƒb. R(a,b)

// Function = right-unique + left-total

// Injective (left-unique): distinct inputs â†’ distinct outputs
// Surjective (right-total): every output is reachable
```

### 4.2 Endorelation Properties (when A = B)

```loom
// Reflexive: âˆ€a. R(a,a)
// Symmetric: âˆ€a b. R(a,b) â†’ R(b,a)
// Transitive: âˆ€a b c. R(a,b) âˆ§ R(b,c) â†’ R(a,c)
// Antisymmetric: âˆ€a b. R(a,b) âˆ§ R(b,a) â†’ a = b

// Equivalence = reflexive + symmetric + transitive
// Partial order = reflexive + antisymmetric + transitive
// Strict order = irreflexive + transitive
```

### 4.3 RelationProperties Bitflags

```rust
pub struct RelationProperties(u16);

impl RelationProperties {
    // Heterogeneous properties (any A Ã— B)
    pub const FUNCTIONAL: Self   = Self(0b00000001);  // Right-unique
    pub const TOTAL: Self        = Self(0b00000010);  // Left-total
    pub const INJECTIVE: Self    = Self(0b00000100);  // Left-unique
    pub const SURJECTIVE: Self   = Self(0b00001000);  // Right-total

    // Endorelation properties (only when A = B)
    pub const REFLEXIVE: Self     = Self(0b00010000);
    pub const SYMMETRIC: Self     = Self(0b00100000);
    pub const TRANSITIVE: Self    = Self(0b01000000);
    pub const ANTISYMMETRIC: Self = Self(0b10000000);

    // Compound properties
    pub const FUNCTION: Self = Self(0b00000011);      // FUNCTIONAL | TOTAL
    pub const BIJECTION: Self = Self(0b00001111);     // FUNCTION | INJECTIVE | SURJECTIVE
    pub const EQUIVALENCE: Self = Self(0b01110000);   // REFLEXIVE | SYMMETRIC | TRANSITIVE
    pub const PARTIAL_ORDER: Self = Self(0b11010000); // REFLEXIVE | ANTISYMMETRIC | TRANSITIVE
}
```

### 4.4 Examples

| Relation | Properties | Category |
|----------|-----------|----------|
| Equality (=) | Equivalence | Any |
| Less than (<) | Strict order | Numbers |
| Subset (âŠ†) | Partial order | Sets |
| Divides | Partial order | Integers |
| "borders" | Symmetric | Countries/Oceans |
| "parent of" | None of the above | People |
| sqrt: â„• â†’ â„ | Function | Numbers |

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

**Status:** â³ Planned for Phase 18

```loom
struc{Functor, <F: * -> *>, {  // F is a value space constructor
    map(<A, B>, (A -> B), F<A>) -> F<B>,
    law{identity, â–¡(map(id, fa) â‡” fa)},
    law{composition, â–¡(map(compose(f,g), fa) â‡” map(f, map(g, fa)))}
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
  â†’ Check PSG.implementations for user-defined Eq instances
  â†’ If not found, query MG.implementations index
  â†’ Return: Eq<Int> from MasterGraph
  â†’ Codegen: Call builtin_int_eq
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

**Status:** âœ… IMPLEMENTED (Phase 6)

### 7.1 Value Space Parameter Substitution

**Before:**
```loom
fn{map, {f, list}, ...}  // Generic: A, B unknown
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
//   Tag: 8 bytes + Some: 8 bytes = 16 bytes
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
  let{handle, open{path},  // handle: FileHandle (affine)
    let{contents, read{handle},  // handle consumed here
      close{handle}}}}  // Error: handle already used!
```

**Properties:**
- Prevents use-after-move
- Prevents use-after-free
- Grounded in linear logic

### 8.2 Unrestricted Carriers (Use-Many)

Unrestricted carriers can be used multiple times:

```loom
let{x, 42,
  let{y, builtin_int_add{x, 1},  // x used
    builtin_int_mul{x, 2}}}  // x used again - OK!
```

**Examples:** `Int`, `Bool`, `Char`

---

## Cross-References

- **Previous:** [Core Semantics](02_core_semantics.md)



================================================================================
File: docs/specfications/04_compilation_pipeline.md
================================================================================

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

âœ… **IMPLEMENTED** (Phase 13 ALP Architecture)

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
  â†’ Check PSG.law_claims for local proof
  â†’ If not found, query MG.operation_to_laws index
  â†’ Return: [Functor.identity, Functor.composition]
```

#### Dual-Query Examples

**Example 1: Binding Resolution**
```
Symbol: "Option"
  â†’ PSG.check("Option") â†’ Not found
  â†’ MasterGraph.check("Option") â†’ Found (built-in carrier)
  â†’ Result: Bind to MG.carriers["Option"]
```

**Example 2: Instance Resolution**
```
Contract: Show<MyCustomType>
  â†’ PSG.implementations["Show"].find(MyCustomType) â†’ Found!
  â†’ Result: Use user's impl
```

**Example 3: Law Verification**
```
Operation: user_map (custom functor)
Claim: "obeys Functor.identity"
  â†’ PSG.law_claims[user_map] â†’ Contains proof node
  â†’ Verify proof against MG.laws["Functor.identity"]
  â†’ Result: Verified âœ“
```

### 4.1.3 Index Coordination

âœ… **IMPLEMENTED** (Phase 13 ALP Architecture)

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

âœ… **IMPLEMENTED** (Week 8 - Jenkins Ruling #4)

**INVARIANT-4.1.4a (Phase Monotonicity):** PCG phase can only advance forward (Surface â†’ Categorical â†’ Optimized â†’ Codegen), never backward.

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
pcg.transition_to(CompilerPhase::Categorical)?;  // OK: Surface â†’ Categorical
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

âœ… **IMPLEMENTED** (Week 6 Architecture Update)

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
| Law verification (cold) | ~5 Âµs | Lazy load on first use |

**Why This Architecture?**

**Avoids:**
- âŒ Runtime JSON parsing (too slow - would be ~500ms)
- âŒ Rebuild on every loomc invocation (too slow - would be ~42s)
- âŒ Shipping 270MB JSON with loomc binary (too large)

**Achieves:**
- âœ… Fast loomc startup (<10ms cache load)
- âœ… Small binary size (mastergraph adds ~6 MB)
- âœ… Incremental builds (cache only rebuilds if mathlib.json changes)
- âœ… Lazy loading (cold cache only if needed)

---

## 4.3 Program Structure Graph (PSG)

âœ… **IMPLEMENTED** (Phase 3 of pipeline)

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

âœ… **IMPLEMENTED** (Core data structure)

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

âœ… **IMPLEMENTED** (Week 8: 8 phases including categorical elaboration)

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
    â†“
[Phase 1] PARSING â†’ Skeletal PCG (Parent edges only)
    â†“
[Phase 2] BINDING â†’ + Binding edges (name resolution)
    â†“
[Phase 3] PSG EXTRACTION â†’ Program structure graph built
    â†“
[Phase 4] FLOW INFERENCE â†’ + DataFlow + Causal edges
    â†“
[Phase 5] TCO DETECTION â†’ Mark tail-recursive lambdas
    â†“
[Phase 6] MONOMORPHIZATION â†’ Resolve generics, compute layouts
    â†“
[Phase 7] MATCH DESUGARING â†’ Expand match{} to if/let
    â†“
[Phase 7.5] CATEGORICAL ELABORATION â†’ Transform to Cat* combinators (Week 8)
    â†“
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

Edges: Parent only (1â†’2, 1â†’3, 1â†’4, etc.)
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
  4. If not found â†’ BindingError
```

**Example After Phase 2:**
```
[5] Symbol(name="builtin_int_add")
    â†“ Binding edge
    [MG] Builtin function "builtin_int_add"

[6] Symbol(name="x")
    â†“ Binding edge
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
- Find all `struc{...}` nodes â†’ Extract to PSG as StructureNode
- Find all `impl{...}` nodes â†’ Extract to PSG as ImplementationNode
- Find all `fn{...}` nodes â†’ Extract to PSG as FunctionNode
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
[x definition] â†’ DataFlow â†’ [x use in add]
[add result] â†’ DataFlow â†’ [y definition]
[y definition] â†’ DataFlow â†’ [y use in return]
```

**Related Sections:**
- See [Section 03 (Algebraic Foundations)](03_structure_relation.md) for lifetime analysis details

---

### Phase 5: TCO Detection {#spec-4.5.5}

âœ… **IMPLEMENTED** (Phase 15 Week 1)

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
  4. If yes â†’ set is_tail_recursive = true
```

**Example:**
```loom
fn{factorial, {n, acc},
  if{builtin_int_eq{n, 0},
    acc,
    factorial{builtin_int_sub{n, 1}, builtin_int_mul{acc, n}}}}
    // ^^^^^^^^^ tail call - will be optimized to loop
```

**Performance:** ~341Âµs overhead (tested with 200-city TSP)

**Related Sections:**
- See [Section 6.4 (Tail Call Optimization)](06_optimization.md#64-tail-call-optimization) for detailed TCO coverage

---

### Phase 6: Monomorphization

**Input:** PCG with generic value spaces
**Output:** PCG with concrete value spaces and layouts
**Implementation:** `src/compiler/monomorphization.rs` (45,417 lines)

**What It Does:**
- Resolve value space parameters: `List<A>` â†’ `List<Int>`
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

âœ… **IMPLEMENTED** (Week 8 - Iron Bridge)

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
| CatIdentity | id : A â†’ A | Returns input unchanged |
| CatCompose | f âˆ˜ g | Sequential application |
| CatFanout | âŸ¨f, gâŸ© | Apply both f and g, return pair |
| CatFst | Ï€â‚ : AÃ—B â†’ A | First projection |
| CatSnd | Ï€â‚‚ : AÃ—B â†’ B | Second projection |
| CatUnit | () | Terminal object |
| CatInl | inl : A â†’ A+B | Left injection |
| CatInr | inr : B â†’ A+B | Right injection |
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
1. Î»x. x           âŸ¹  I                    (Identity)
2. Î»x. E   (xâˆ‰E)   âŸ¹  K E                  (Constant)
3. Î»x. E F         âŸ¹  S (Î»x.E) (Î»x.F)      (Application)
4. Î»x. Î»y. E       âŸ¹  Î»x. (Î»y. E)          (Nested)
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
  â†“
PSG Extraction (Phase 3) needs: Binding edges to find struc/impl/fn nodes
  â†“
Flow Inference (Phase 4) needs: PSG for carrier information
  â†“
TCO Detection (Phase 5) needs: Flow edges to find tail positions
  â†“
Monomorphization (Phase 6) needs: PSG for structure layouts
  â†“
Match Desugaring (Phase 7) needs: PSG for constructor tags
  â†“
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

âœ… **IMPLEMENTED**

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

âœ… **IMPLEMENTED**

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

âœ… **IMPLEMENTED**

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

âœ… **IMPLEMENTED** (Week 8 - Iron Bridge)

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

**Trampoline Infrastructure:** âœ… **COMPLETE** (Phase 20.1)

The categorical backend now supports full higher-order function compilation through a universal trampoline registry:

**Implementation** (`src/codegen/trampoline_registry.rs` - 427 lines):
- **TrampolineRegistry:** Thread-safe RwLock-protected HashMap mapping NodeId â†’ fn_ptr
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

**Phase 7.5 (Week 8 - âœ… COMPLETE):** Categorical Elaboration
- âœ… Bracket abstraction (Turner's algorithm)
- âœ… 15 categorical combinators (all fully implemented)
- âœ… CompilerPhase tracking
- âœ… categorical_backend.rs (Cranelift compilation)
- âœ… Trampoline infrastructure (Phase 20.1)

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





================================================================================
File: docs/specfications/05_runtime_primitives.md
================================================================================


// docs\specifications\05_runtime_primitives.md
## Navigation

**Previous:** [Compilation Pipeline](04_compilation_pipeline.md)
**Next:** [Optimization](06_optimization.md)
**Up:** [README](README.md)

---

## Table of Contents

1. [The Micro-Kernel Philosophy](#1-the-micro-kernel-philosophy)
2. [Runtime Primitives](#2-runtime-primitives)
3. [Integer Operations](#3-integer-operations)
4. [Boolean Operations](#4-boolean-operations)
5. [String Operations](#5-string-operations)
6. [Comparison Operations](#6-comparison-operations)
7. [I/O Operations](#7-io-operations)
8. [Memory Operations](#8-memory-operations)
9. [Collection Operations](#9-collection-operations)
10. [FFI Calling Convention](#10-ffi-calling-convention)

---

## 1. The Micro-Kernel Philosophy

Loom's runtime provides the **minimal set of primitives** necessary to interface with the host OS and perform essential operations that cannot be expressed in Pure Loom.

**Design Principle:**
> Keep the runtime micro-kernel small (~200 LOC of essential primitives), and build everything else in Pure Loom on top.

**Benefits:**
- **Self-hosting:** Minimal FFI boundary reduces bootstrap requirements
- **Portability:** Small runtime easily ported to new platforms
- **Verification:** Smaller trusted computing base
- **Performance:** Runtime primitives are highly optimized native code

### What Belongs in the Runtime?

**Included in Runtime (~200 LOC):**
- Memory allocation (`loom_alloc`, `loom_free`)
- Process control (`exit`, `abort`, `panic`)
- File I/O (`loom_read_file`)
- Environment access (`argc`, `argv`)
- String operations (heap management)

**Built in Pure Loom (stdlib/):**
- Collections (List, Map, Set, Vector)
- Higher-order functions (map, filter, fold)
- Functor/Monad instances
- Pattern matching utilities

---

## 2. Runtime Primitives

### 2.1 Runtime Safety

```loom
loom_panic{message: String} -> Never
  // Controlled error termination with diagnostic message
  // Prints to stderr, exits with code 1

loom_abort{} -> Never
  // Immediate termination without cleanup
  // Exits with code 2

loom_exit{code: Int} -> Never
  // Normal program exit with status code
```

**Usage:**
```loom
fn{safe_divide, {x, y},
  if{builtin_int_eq{y, 0},
    loom_panic{"Division by zero!"},
    builtin_int_div{x, y}}}
```

### 2.2 CLI Arguments

```loom
loom_env_argc{} -> Int
  // Return argument count (includes program name at index 0)

loom_env_arg{index: Int} -> String
  // Return argument at index (0-based)
```

**Usage:**
```loom
fn{main, {},
  if{builtin_int_eq{loom_env_argc{}, 1},
    loom_print{"Usage: program <filename>"},
    let{filename, loom_env_arg{1},
      process_file{filename}}}}
```

### 2.3 File I/O

```loom
loom_read_file{path: String} -> String
  // Read entire file into string
  // Returns null pointer (0x0) if file not found
```

**Safe Wrapper:**
```loom
fn{safe_read, {path},
  let{contents, loom_read_file{path},
    if{builtin_int_eq{contents, 0x0},
      loom_panic{string_concat{"File not found: ", path}},
      contents}}}
```

---

## 3. Integer Operations

### Arithmetic

```loom
builtin_int_add{x: Int, y: Int} -> Int     // x + y
builtin_int_sub{x: Int, y: Int} -> Int     // x - y
builtin_int_mul{x: Int, y: Int} -> Int     // x * y
builtin_int_div{x: Int, y: Int} -> Int     // x / y (integer division)
builtin_int_mod{x: Int, y: Int} -> Int     // x % y (remainder)
```

### Numeric Functions

```loom
builtin_int_abs{x: Int} -> Int             // |x|
builtin_int_negate{x: Int} -> Int          // -x
builtin_int_signum{x: Int} -> Int          // -1, 0, or 1
builtin_int_min{x: Int, y: Int} -> Int     // minimum
builtin_int_max{x: Int, y: Int} -> Int     // maximum
builtin_int_clamp{x: Int, min: Int, max: Int} -> Int
```

### Bitwise Operations

```loom
builtin_int_xor{x: Int, y: Int} -> Int     // x ^ y
builtin_int_shl{x: Int, n: Int} -> Int     // x << n
builtin_int_shr{x: Int, n: Int} -> Int     // x >> n
```

---

## 4. Boolean Operations

```loom
builtin_bool_and{x: Bool, y: Bool} -> Bool   // x && y
builtin_bool_or{x: Bool, y: Bool} -> Bool    // x || y
builtin_bool_not{x: Bool} -> Bool            // !x
```

**Note:** These are **not short-circuiting**. Use `if{}` for short-circuit evaluation.

---

## 5. String Operations

### Construction and Inspection

```loom
string_empty{} -> String
  // Create empty string ""

string_length{s: String} -> Int
  // Get byte length (NOT character count!)

string_concat{s1: String, s2: String} -> String
  // Concatenate two strings
```

### Conversion

```loom
int_to_string{value: Int} -> String
  // Convert integer to decimal string

string_from_char{ch: Int} -> String
  // Create single-character string from Unicode codepoint

builtin_int_show{x: Int} -> String
  // Same as int_to_string

builtin_bool_show{x: Bool} -> String
  // "true" or "false"
```

**Important:** `string_length` returns **byte count**, not Unicode character count.

```loom
string_length{"Hello"}    // 5
string_length{"ä½ å¥½"}     // 6 (bytes, not chars!)
```

---

## 6. Comparison Operations

### Equality

```loom
builtin_int_eq{x: Int, y: Int} -> Bool
builtin_int_neq{x: Int, y: Int} -> Bool
builtin_bool_eq{x: Bool, y: Bool} -> Bool
builtin_bool_neq{x: Bool, y: Bool} -> Bool
```

### Ordering

```loom
builtin_int_compare{x: Int, y: Int} -> Ordering
  // Returns: -1 (Less), 0 (Equal), 1 (Greater)

builtin_int_lt{x: Int, y: Int} -> Bool   // x < y
builtin_int_le{x: Int, y: Int} -> Bool   // x <= y
builtin_int_gt{x: Int, y: Int} -> Bool   // x > y
builtin_int_ge{x: Int, y: Int} -> Bool   // x >= y
```

---

## 7. I/O Operations

### Console Output

```loom
loom_print{message: String} -> Unit
  // Print to stdout with newline

loom_eprint{message: String} -> Unit
  // Print to stderr with newline

loom_print_int{value: Int} -> Unit
  // Debug helper: print integer to stdout
```

**Examples:**
```loom
loom_print{"Hello, World!"}
loom_print_int{42}
loom_eprint{string_concat{"WARNING: ", message}}
```

---

## 8. Memory Operations

### Allocation

```loom
loom_alloc{size: Int} -> Ptr
  // Allocate heap memory (bytes)

loom_free{ptr: Ptr} -> Unit
  // Deallocate memory
```

**Note:** Most Loom code uses automatic reference counting. Manual `alloc`/`free` is only for FFI interop.

### Runtime Value Representation

**LoomValue** - 128-bit FFI-safe tagged union:

| Tag | Value | Description |
|-----|-------|-------------|
| 0 | `TAG_INT` | Inline integer |
| 1 | `TAG_FLOAT` | Inline float (NaN canonicalized) |
| 2 | `TAG_REF` | Pointer to heap structure |
| 3 | `TAG_EXSET` | Pointer to ExtensionalSet |
| 4 | `TAG_UNIT` | Unit value |

---

## 9. Collection Operations

### Tuples

```loom
tuple_alloc_2{a: A, b: B} -> Pair<A, B>
fst{pair: Pair<A, B>} -> A
snd{pair: Pair<A, B>} -> B
tuple_get_field{tuple: Tuple, index: Int} -> Value
```

### Arrays

```loom
array_alloc{size: Int} -> Array
array_get{arr: Array, index: Int} -> Value
array_set{arr: Array, index: Int, value: Value} -> Unit
array_length{arr: Array} -> Int
```

### Vectors (Dynamic)

```loom
vector_new{} -> Vector
vector_push{vec: Vector, value: Value} -> Unit
vector_get{vec: Vector, index: Int} -> Value
vector_length{vec: Vector} -> Int
```

### Maps

```loom
map_new{} -> Map<String, Int>
map_insert{map: Map, key: String, value: Int} -> Unit
map_get{map: Map, key: String} -> Option<Int>
map_contains{map: Map, key: String} -> Bool
```

### Extensional Sets (Persistent HAMT)

```loom
set_new{} -> ExtensionalSet
set_insert{set: ExtensionalSet, value: LoomValue} -> ExtensionalSet
set_contains{set: ExtensionalSet, value: LoomValue} -> Bool
set_remove{set: ExtensionalSet, value: LoomValue} -> ExtensionalSet
set_size{set: ExtensionalSet} -> Int
```

**Key Properties:**
- **Persistent:** insert/remove return NEW set, original unchanged
- **Structural Sharing:** O(logâ‚ƒâ‚‚ n) space for modifications
- **Structural Equality:** Membership by VALUE, not pointer identity

---

## 10. FFI Calling Convention

All runtime primitives use **C calling convention** (`extern "C"`).

### Carrier Mapping

| Loom Carrier | C Type | Size |
|--------------|--------|------|
| `Int` | `int64_t` | 8 bytes |
| `Bool` | `uint8_t` | 1 byte |
| `String` | `const char*` | 8 bytes (pointer) |
| `Unit` | `void` | 0 bytes |
| `Ptr` | `void*` | 8 bytes |
| `Never` | `_Noreturn` | N/A |

### Calling Semantics

**By-Value (Primitives):**
```loom
extern fn add: {x: Int, y: Int} -> Int
// Compiles to: int64_t add(int64_t x, int64_t y);
```

**By-Pointer (Aggregates):**
```loom
extern fn process: {data: List<Int>} -> Unit
// Compiles to: void process(void* data);
```

**String Lifetime:**
Strings returned from runtime are **owned** by caller. The compiler inserts automatic reference counting.

---

## Primitives Summary

| Category | Count | Key Functions |
|----------|-------|---------------|
| **Integer** | 15 | add, sub, mul, div, mod, abs, min, max |
| **Boolean** | 5 | and, or, not, eq, neq |
| **String** | 6 | concat, length, from_char, int_to_string |
| **Comparison** | 8 | eq, neq, lt, le, gt, ge, compare |
| **I/O** | 8 | print, eprint, read_file, argc, arg |
| **Memory** | 4 | alloc, free, panic, exit |
| **Collections** | 20+ | tuple, array, vector, map, set |

**Total:** ~88 language primitives

---




