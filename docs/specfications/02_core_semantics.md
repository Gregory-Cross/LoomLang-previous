# Core Semantics

## Navigation

**Previous:** [Introduction](01_introduction.md)
**Next:** [Algebraic Theories, Models, and Evidence](03_structure_relation.md)
**Up:** [README](README.md)

This document describes Loom's current semantic pipeline and the language-level
meaning preserved by that pipeline. Compiler phase types are named where they
form a conformance boundary; physical layouts and native calling conventions
remain representation concerns rather than definitions of mathematical values.

## 1. Semantic pipeline

Loom compilation proceeds through distinct typed modules:

```text
SurfaceGraph
    named syntax, lexical scopes, and patterns
        ↓ binding resolution
BoundGraph
    every name denotes one stable binder
        ↓ categorical elaboration
CatGraph
    point-free categorical morphisms
        ↓ monomorphization
MonoCatModule
    concrete objects and morphism signatures
        ↓ static evidence resolution and erasure
MonoCatModule with resolved models
        ↓ callable, effect, representation, and ownership planning
LirModule
    SSA control flow and explicit logical operations
        ↓ ownership validation
OwnershipValidatedLirModule
        ↓ target-specific storage legalization
BackendLegalLirModule
        ↓ native emission
native artifact
```

These are separate representations, not phases of one mutable graph. Each
boundary establishes invariants that later phases may rely on.

### 1.1 Names and binders

Source names are human notation. `BoundGraph` resolves lexical scope,
shadowing, module definitions, and imports to stable binder identities.
Categorical elaboration then removes variable references and expresses data
flow using morphisms such as:

```text
Identity       Compose        Fanout
Fst / Snd      Curry / Eval   Inl / Inr / Case
Constant       Primitive      Fix / CurrentClosure
```

Names cease to be semantic identities after binding. Later phases never search
source scopes to identify a runtime value.

### 1.2 Categorical composition

For `Compose(outer, inner)`, the inner morphism is evaluated first and its
result is supplied to the outer morphism:

```text
input ──inner──▶ intermediate ──outer──▶ output
```

Products retain their exact association. `(A × B) × C` and `A × (B × C)` are
canonically isomorphic but are not interchangeable representation trees.

### 1.3 Strict evaluation

Loom is strict:

- arguments are evaluated before application;
- let-bound expressions are evaluated when the binding is entered;
- a conditional evaluates its condition and exactly one branch;
- evaluation order is preserved by categorical and SSA control flow;
- status-producing operations preserve their established failure order.

## 2. Functions and callables

Functions are first-class values. A complete native callable has exactly two
physical components:

```text
FunctionRef
EnvironmentRef
```

The callable's `RepresentationId` carries its exact entry signature. Two
callables may share the same two-pointer layout while accepting different
domains or producing different codomains. Callable identity is therefore not
reconstructed from pointer fields.

The native closure-entry convention is conceptually:

```text
RuntimeContextRef
HiddenEnvironmentRef
flattened user argument components
ResultAreaRef
    → NativeStatus
```

All components use the selected target's pointer types and ABI classification.
No universal `i64` word represents both integers and pointers.

### 2.1 Currying and evaluation

`Curry` materializes a callable with a finalized environment plan. `Eval`
invokes a callable using the entry signature attached to its representation.
A primitive may remain uncurried:

```text
add : I64 × I64 → I64
```

and may be curried explicitly when a curried value is required. Product
application and multiple semantic applications remain distinct.

### 2.2 Closure environments

Closure environments use finalized target-aware schemas. Layout planning may
sort compiler-private physical units, while logical capture mappings preserve
source identity. A callable capture remains one contiguous unit:

```text
unit + 0             FunctionRef
unit + pointer_size  EnvironmentRef
```

Nested closures form a graph of separately allocated environments. Layout
optimization may reorder fields within one environment node; it must never
recursively flatten ownership boundaries across that graph.

## 3. Products, sums, and ownership

Products own every active managed field simultaneously. A total-consuming
destructure atomically replaces one parent ownership obligation with the full
set of transferred child obligations. Partial destructive movement is rejected.

Storage determines whether destructive transfer is valid:

```text
direct SSA aggregate       → total transfer
exclusive stack aggregate → total transfer, then end lifetime
immortal aggregate         → immortal projection/copy
shared RC heap aggregate   → destructive extraction rejected
```

An RC reference does not prove unique allocation ownership. A projected field
from shared storage is borrowed and must be retained explicitly to escape.

### 3.1 Materialized sums

A materialized binary sum has variant-disjoint storage:

```text
tag
aligned left region
aligned right region
tail padding
```

Construction initializes only the active typed region and writes the tag as
the publication commit marker. Inactive typed fields are semantic poison and
have no physical stores; padding has no semantic identity.

Sum ownership is tag-sensitive. Drop glue validates the tag, loads only the
active variant's owned managed fields, and releases only those fields. An
invalid tag is a fatal runtime invariant violation. Phantom control sums remain
CFG values and do not enter the materialized-memory pipeline.

## 4. Recursion

`CatFix` and `CurrentClosure` provide complete recursion semantics:

- static recursive calls use declaration-first native identities;
- non-tail recursion uses ordinary calls and status propagation;
- self-tail recursion jumps to a dedicated internal loop header;
- captured recursion borrows the current environment;
- mutual recursion uses the existing declaration table;
- recursive closure construction does not retain itself.

The formal ABI entry block performs one-time entry setup and then jumps to the
loop header. A self-tail recurrence never branches to Cranelift's formal entry
block and never re-executes the prologue.

Consumed managed parameters become callee-owned at the native call boundary.
Entry cleanup bindings exist before any fallible prologue operation. Guard
failure releases those obligations without decrementing recursion depth;
successful entry transfers them into the body ownership frame.

## 5. Static and dynamic algebraic evidence

An evidence requirement has exactly one disposition:

```text
Static
    exact model selected during specialization
    evidence erased before callable materialization

Runtime
    represented explicitly by a runtime dictionary
```

Unresolved ghost evidence is invalid.

<a id="static-evidence"></a>
### 5.1 Static evidence

Static evidence affects model selection and specialization identity but has no
runtime existence. After evidence erasure it contributes no:

- function or block parameter;
- jump argument;
- closure capture;
- representation component;
- ownership atom;
- stack slot;
- native ABI component.

An intrinsic model operation lowers to the established LIR primitive. A
compound model operation lowers to a direct static call. Different model
identities remain distinct specializations even when their native ABIs match.

Evidence quality is checked per required law under the compilation session's
`EvidencePolicy` before erasure or LIR construction.

<a id="runtime-dictionaries"></a>
### 5.2 Runtime dictionaries

Dynamic evidence is an immutable aggregate derived from an algebraic theory.
Method fields are complete callable pairs; distinguished runtime values may be
ordinary value fields. Proof certificates do not occupy dictionary memory
unless a future reflective feature explicitly requires them.

Dictionary identity is separated into:

```text
DictionarySchema
    physical bytes and logical-to-physical field mappings

DictionarySiteStoragePlan
    static, stack, or RC heap placement and field ownership

DictionaryDescriptor
    schema plus complete owned-field destruction profile
```

An immortal static dictionary is artifact-owned data containing real
`FunctionRef` and `EnvironmentRef` components. Intrinsics receive generated
callable thunks when they cross a dynamic evidence boundary.

A nonescaping dictionary may use a fixed stack slot. Every owned managed field
is destroyed before the slot lifetime ends on normal, failure, early-return,
branch, and loop-exit paths. Reusing a slot requires a complete new
initialization.

An escaping dictionary uses descriptor-backed RC storage. Publication follows
complete initialization. Generated drop glue loads and releases only owned
managed fields and never releases a `FunctionRef`.

Method projection produces a callable borrowed from the dictionary region.
Direct invocation adds no retain. An escaping method requires one explicit
promotion retain, after which the dictionary may be destroyed while the
promoted method remains callable.

Published dictionary payloads are immutable. `readonly` native loads require a
separate proof that the referenced payload is immutable and alive for the
complete function invocation; publication alone is insufficient.

## 6. Representation and validation

A mathematical carrier is not its machine representation. Representation
classification determines target-specific layout, passing mode, callable ABI,
alignment, storage, and ownership operations only after semantic objects are
concrete.

The backend consumes `BackendLegalLirModule`. It does not infer:

- source binding or categorical meaning;
- callable signatures from pointer fields;
- inactive sum variants from poison operands;
- dictionary method identity from offsets;
- ownership from pointer identity.

Produced modules pass centralized validators for categorical signatures,
representation layouts, ownership dataflow, SSA, storage capabilities, native
ABI legality, and backend preflight.

## 7. Optimization boundary

Semantic optimization must preserve exact signatures, effects, totality/status
behavior, and ownership behavior. Algebraic laws authorize rewrites only for
the exact resolved model and accepted evidence policy. Allocation-changing
fusion requires stronger operational evidence than an extensional algebraic
law alone.

The first categorical e-graph experiment is feature-gated, typed, bounded, and
fail-closed. It does not make historical greedoid or matroid optimality claims.
