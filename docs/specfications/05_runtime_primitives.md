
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
string_length{"你好"}     // 6 (bytes, not chars!)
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
- **Structural Sharing:** O(log₃₂ n) space for modifications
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
