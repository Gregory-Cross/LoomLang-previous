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
    op(A, A) -> A,          // operation
    id() -> A,              // element (nullary operation)
    law{assoc, ...},        // law
}}
```

### 1.2 Relation

A **Relation** is a subset of A × B. That's it.

```
Relation<A, B> = { (a, b) | some condition holds }
              ≅ A × B → Bool
              ≅ A → B → Bool  (curried)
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
│   Examples: "is related to", "borders", "knows"
│
├── Functional relation (right-unique: each a maps to ≤1 b)
│   = Partial Function
│   Examples: "biological father of", integer division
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
│   ├── Monoid, Group, Ring, ... (with functional relations)
│   ├── PartialOrder, Equivalence, ... (with general relations)
│   ├── Category (two-carrier structure)
│   └── Any user-defined structure
│
└── Relation (subset of A × B)
    ├── Any relation (partial, multi-valued)
    ├── Function (right-unique + left-total relation)
    │   └── Morphism (structure-preserving function)
    │       ├── Functor (morphism in Cat)
    │       └── NatTrans (morphism in [C,D])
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
Carrier (Data)  ←  Implementation (Proof)  →  Contract (Interface)
   ↓                      ↓                         ↓
Int, List<A>         Ord<Int>              Eq, Ord, Monoid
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
    one() -> A,  // ← Nullary operation (identity element)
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
struc{Functor, <F: * -> *>, {  // F is a value space constructor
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