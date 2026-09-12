// docs\specifications\07_stdlib.md
## Navigation

**Previous:** [Optimization](06_optimization.md)
**Next:** [Tooling](08_tooling.md)
**Up:** [README](README.md)

---

## Table of Contents

1. [Core Philosophy](#1-core-philosophy)
2. [Organization](#2-organization)
3. [Core Carriers](#3-core-carriers)
4. [Core Contracts](#4-core-contracts)
5. [Standard Implementations](#5-standard-implementations)
6. [Migration Status](#6-migration-status)

---

## 1. Core Philosophy

Loom's standard library leverages formally verified mathematical libraries and follows a unified organizing principle:

> **Every operation lives in the minimal Contract that defines its mathematical requirements.**

This eliminates arbitrary utility modules and leverages Loom's `struc`/`impl` architecture for mathematical coherence and discoverability.

### 1.1. Four Categories of Structures

1. **Contract Structures** (Interfaces): Define operations and laws without implementation
2. **Carrier Structures** (Data Types): Define fundamental data shapes via `layout`
3. **Implementation Blocks**: Connect Carriers to Contracts via `impl`
4. **Effect Structure**: Handle side effects via `IO<A>`

---

## 2. Organization

The standard library is organized by mathematical role rather than domain:

```
stdlib/
├── carriers/           # Data types with runtime representation
│   ├── option.loom     # Option<A>
│   ├── list.loom       # List<A>
│   ├── result.loom     # Result<T, E>
│   ├── either.loom     # Either<A, B>
│   ├── pair.loom       # Pair<A, B>
│   ├── string.loom     # String operations
│   └── ...
│
├── contracts/          # Algebraic specifications
│   ├── eq.loom         # Equality
│   ├── ord.loom        # Ordering
│   ├── show.loom       # String representation
│   ├── functor.loom    # Functors
│   ├── monad.loom      # Monads
│   └── ...
│
├── implementations/    # Instances connecting carriers to contracts
│   ├── list.loom       # List implementations (Functor, Monad, etc.)
│   ├── option.loom     # Option implementations
│   └── ...
│
├── functors/           # Higher-order patterns
│   └── ...
│
└── categories/         # Categorical structures
    └── ...
```

**Convention:** Organize by mathematical role (carriers, contracts, implementations) rather than by domain.

---

## 3. Core Carriers

Carriers are data types with concrete runtime representation.

### 3.1. Sum Types

#### Option<A>

**Status:** ✅ Pure Loom (Phase 15)

```loom
struc{Option, <A>, {
    layout{None{}, Some{value: A}}
}}
```

**Operations:**
- `map: (A -> B, Option<A>) -> Option<B>`
- `bind: (Option<A>, A -> Option<B>) -> Option<B>`
- `unwrap_or: (Option<A>, A) -> A`
- `is_some: Option<A> -> Bool`
- `is_none: Option<A> -> Bool`

#### Result<T, E>

**Status:** ✅ Pure Loom (Phase 15)

```loom
struc{Result, <T, E>, {
    layout{Ok{value: T}, Err{error: E}}
}}
```

**Operations:**
- `map: ((T -> U), Result<T, E>) -> Result<U, E>`
- `map_err: ((E -> F), Result<T, E>) -> Result<T, F>`
- `bind: (Result<T, E>, T -> Result<U, E>) -> Result<U, E>`
- `unwrap_or: (Result<T, E>, T) -> T`

#### Either<A, B>

```loom
struc{Either, <A, B>, {
    layout{Left{value: A}, Right{value: B}}
}}
```

### 3.2. Collections

#### List<A>

**Status:** ✅ Pure Loom (Phase 15)

```loom
struc{List, <A>, {
    layout{Nil{}, Cons{head: A, tail: List<A>}}
}}
```

**Operations:**
- `map: ((A -> B), List<A>) -> List<B>`
- `filter: ((A -> Bool), List<A>) -> List<A>`
- `fold_left: ((B, A -> B), B, List<A>) -> B`
- `fold_right: ((A, B -> B), List<A>, B) -> B`
- `append: (List<A>, List<A>) -> List<A>`
- `length: List<A> -> Int`
- `reverse: List<A> -> List<A>`
- `head: List<A> -> Option<A>`
- `tail: List<A> -> Option<List<A>>`

#### Vector<A>

**Status:** ⏳ Runtime (planned migration to Pure Loom in Phase 17)

```loom
struc{Vector, <A>, {
    // Layout hidden - persistent tree-based
    empty() -> Vector<A>,
    length(Vector<A>) -> Int,
    get(Vector<A>, Int) -> Option<A>,
    push(Vector<A>, A) -> Vector<A>,
}}
```

**Properties:**
- O(log n) random access
- O(1) amortized append
- Persistent (immutable)

#### Map<K, V>

**Status:** ⏳ Runtime

```loom
struc{Map, <K, V>, {
    // Layout hidden - balanced tree
    // Requires: impl{Ord, K}
    empty() -> Map<K, V>,
    insert(Map<K, V>, K, V) -> Map<K, V>,
    lookup(Map<K, V>, K) -> Option<V>,
    remove(Map<K, V>, K) -> Map<K, V>,
}}
```

#### Set<A>

**Status:** ⏳ Runtime

```loom
struc{Set, <A>, {
    // Layout hidden - balanced tree
    // Requires: impl{Ord, A}
    empty() -> Set<A>,
    insert(Set<A>, A) -> Set<A>,
    member(Set<A>, A) -> Bool,
    remove(Set<A>, A) -> Set<A>,
}}
```

### 3.3. Product Types

#### Pair<A, B>

```loom
struc{Pair, <A, B>, {
    layout{Pair{fst: A, snd: B}}
}}
```

**Syntax sugar:** `(a, b)`

**Operations:**
- `fst: Pair<A, B> -> A`
- `snd: Pair<A, B> -> B`

#### Triple<A, B, C>

```loom
struc{Triple, <A, B, C>, {
    layout{Triple{first: A, second: B, third: C}}
}}
```

### 3.4. Primitives

- `Int`: Arbitrary precision integers
- `Bool`: Boolean values (`true`, `false`)
- `String`: UTF-8 strings
- `Char`: Unicode characters
- `Unit`: The singleton carrier

**Note:** No floating-point carriers - they violate algebraic laws. Use `Rational` or `Real` (continued fractions) instead.

---

## 4. Core Contracts

Contracts define abstract interfaces with laws.

### 4.1. Comparison

#### Eq<A>

```loom
struc{Eq, <A>, {
    eq(A, A) -> Bool,
    law{reflexive, □(eq(a, a))},
    law{symmetric, □(eq(a, b) ⇔ eq(b, a))}
}}
```

#### Ord<A>

```loom
struc{Ord, <A>, {
    compare(A, A) -> Ordering,
    min(A, A) -> A,        // Derived operations
    max(A, A) -> A,
    law{transitive, □(compare(a,b) = LT ∧ compare(b,c) = LT → compare(a,c) = LT)}
}}
```

### 4.2. Conversions

#### Show<A>

```loom
struc{Show, <A>, {
    show(A) -> String,
}}
```

#### Parse<A>

```loom
struc{Parse, <A>, {
    parse(String) -> Option<A>,
}}
```

### 4.3. Numeric Operations

#### Signed<A>

```loom
struc{Signed, <A>, {
    negate(A) -> A,
    abs(A) -> A,
}}
```

#### EuclideanDomain<A>

```loom
struc{EuclideanDomain, <A>, {
    gcd(A, A) -> A,
    lcm(A, A) -> A,
    quot(A, A) -> A,
    rem(A, A) -> A,
}}
```

### 4.4. Algebraic Structures

#### Semigroup<A>

```loom
struc{Semigroup, <A>, {
    op(A, A) -> A,
    law{assoc, □(op(op(a,b),c) ⇔ op(a,op(b,c)))}
}}
```

#### Monoid<A>

```loom
struc{Monoid, <A>, {
    op(A, A) -> A,
    id() -> A,  // Nullary operation
    law{assoc, □(op(op(a,b),c) ⇔ op(a,op(b,c)))},
    law{left_id, □(op(id(), x) ⇔ x)},
    law{right_id, □(op(x, id()) ⇔ x)}
}}
```

### 4.5. Categorical Structures

#### Functor<F>

```loom
struc{Functor, <F>, {
    map(<A, B>, (A -> B), F<A>) -> F<B>,
    law{identity, □(map(id, fa) ⇔ fa)},
    law{composition, □(map(compose(f,g), fa) ⇔ map(f, map(g, fa)))}
}}
```

#### Applicative<F>

```loom
struc{Applicative, <F: Functor>, {
    pure(<A>, A) -> F<A>,
    ap(<A, B>, F<A -> B>, F<A>) -> F<B>,
    law{identity, □(ap(pure(id), v) ⇔ v)},
    law{composition, □(ap(ap(ap(pure(compose), u), v), w) ⇔ ap(u, ap(v, w)))},
    law{homomorphism, □(ap(pure(f), pure(x)) ⇔ pure(f(x)))},
    law{interchange, □(ap(u, pure(y)) ⇔ ap(pure(fn{_, {f}, f{y}}), u))}
}}
```

#### Monad<M>

```loom
struc{Monad, <M: Applicative>, {
    bind(<A, B>, M<A>, (A -> M<B>)) -> M<B>,
    law{left_id, □(bind(pure(a), f) ⇔ f(a))},
    law{right_id, □(bind(m, pure) ⇔ m)},
    law{assoc, □(bind(bind(m, f), g) ⇔ bind(m, fn{_, {x}, bind(f{x}, g)}))}
}}
```

### 4.6. Function Combinators

#### Arrow<A, B, C>

```loom
struc{Arrow, <A, B, C>, {
    const(A) -> (B -> A),
    flip((A -> B -> C)) -> (B -> A -> C),
    curry((Pair<A, B> -> C)) -> (A -> B -> C),
}}
```

---

## 5. Standard Implementations

Stdlib provides `impl` blocks connecting primitive carriers to Contracts.

### 5.1. Primitive Implementations

```loom
// Comparison
impl{Eq<Int>, {eq: builtin_int_eq}}
impl{Ord<Int>, {compare: builtin_int_compare}}

// Display
impl{Show<Int>, {show: builtin_int_show}}
impl{Parse<Int>, {parse: builtin_int_parse}}

// Numeric
impl{Signed<Int>, {negate: builtin_int_negate, abs: builtin_int_abs}}
impl{EuclideanDomain<Int>, {gcd: builtin_gcd, lcm: builtin_lcm, quot: builtin_quot, rem: builtin_rem}}
```

### 5.2. Functor Implementations

```loom
// Option is a Functor
impl{Functor<Option>, {
    map: option_map
}}

// List is a Functor
impl{Functor<List>, {
    map: list_map
}}

// Result is a Functor (over T, not E)
impl{Functor<Result<_, E>>, {
    map: result_map
}}
```

### 5.3. Monad Implementations

```loom
// Option is a Monad
impl{Monad<Option>, {
    bind: option_bind,
    pure: option_pure
}}

// List is a Monad
impl{Monad<List>, {
    bind: list_bind,
    pure: list_pure
}}
```

### 5.4. Usage

Operations are accessed via qualified names:

```loom
Ord.min{5, 10}
Parse.parse<Int>{"42"}
Show.show{myValue}
```

Or via direct function calls (after instance resolution):

```loom
eq{x, y}  // Resolves to builtin_int_eq if x: Int
map{f, list}  // Resolves to list_map if list: List<A>
```

---

## 6. Migration Status

### 6.1. Pure Loom (Phase 15 Complete)

**Status:** ✅ Implemented and tested

- `Option<A>` - Sum type with None/Some
- `Result<T, E>` - Sum type with Ok/Err
- `List<A>` - Recursive cons list
- Functor instances for Option, Result, List
- Monad instances for Option, List
- Basic list operations (map, filter, fold, append)

**Key Achievement:** Collections are now written in Pure Loom and compile themselves, proving the compiler's self-hosting capability.

### 6.2. Runtime Primitives (Legacy, to be migrated)

**Status:** ⏳ Still in runtime, planned migration to Pure Loom in Phase 17

- `Vector<A>` - Persistent vector (currently Rust implementation)
- `Map<K, V>` - Balanced tree map
- `Set<A>` - Balanced tree set
- String operations (concat, length, etc.)
- I/O operations

**Migration Plan:**

Phase 17 will migrate these to Pure Loom:
1. Implement persistent data structures in Loom
2. Replace runtime implementations with Loom code
3. Keep only micro-kernel primitives in runtime (~200 LOC)

### 6.3. Micro-Kernel Primitives (Permanent Runtime)

**Status:** ✅ Implemented (Phase 16.5)

These will remain in the runtime as FFI boundary:

- Memory allocation: `loom_alloc`, `loom_free`
- Runtime safety: `loom_panic`, `loom_abort`, `loom_exit`
- Debug output: `loom_print`, `loom_eprint`, `loom_print_int`
- String building: `string_concat`, `int_to_string`, `string_length`
- CLI arguments: `loom_env_argc`, `loom_env_arg`
- File I/O: `loom_read_file`

**See Also:** [Runtime and FFI](05_runtime_and_ffi.md) for details on runtime primitives.

---

## Cross-References

- **Previous:** [Optimization](06_optimization.md) - Compiler optimizations
- **Next:** [Tooling](08_tooling.md) - Development tools
- **See Also:**
  - [Algebraic Foundations](03_type_system.md) - Carriers, Contracts, Implementations
  - [Runtime and FFI](05_runtime_and_ffi.md) - Runtime primitives

---

## Status Notes

✅ **Pure Loom (Phase 15):**
- Option, Result, List carriers
- Functor, Monad implementations
- Basic list operations
- TCO for recursive functions

⏳ **In Runtime (Migration planned):**
- Vector, Map, Set
- String operations
- Persistent data structures

✅ **Micro-Kernel (Permanent):**
- Memory management
- Runtime safety
- Basic I/O
- CLI argument access