# Loom Primitive Restoration Matrix

**Version:** 0.1
**Date:** 2026-08-16
**Status:** Normative roadmap-linked recovery disposition
**Governing authority:** Loom target v0.3.2 and roadmap v0.2.2
**Historical source:** `docs/specfications/LOOM_SPEC.md`, section 9, “Language Primitives (Master Reference)”

## 1. Rule

The historical master reference proves that a capability existed or was
intended in the lost development line. It does not decide the capability’s
modern compiler layer. Every recovered row below receives exactly one primary
disposition:

```text
KERNEL_SEMANTIC
RUNTIME_INTRINSIC
DERIVED_SOURCE_FORM
PURE_LOOM_LIBRARY
MASTERGRAPH_THEORY
OPTIMIZER_RECOGNIZED
TARGET_SPECIFIC
STATIC_ONLY
RESEARCH_ONLY
SUPERSEDED
```

`CURRENT` means the modern equivalent is present in the current authority;
`PLANNED` means scheduled by the roadmap; `DEFERRED` means preserved outside the
current critical profile; `SUPERSEDED` means the recovered representation or
claim must not return. Source visibility and compiler recognition are separate:
an optimizer may recognize a library declaration without making it a primitive.

## 2. Recovered inventory dispositions

### 2.1 Data and value-space constructions (historical 9.1–9.2)

| Recovered name/category | Modern disposition | Target wave/profile | Source-visible | Compiler-recognized | Required upstream semantic machinery | Status | Rationale / historical note |
|---|---|---|---|---|---|---|---|
| `Int` | KERNEL_SEMANTIC | W0/current | Yes | Yes | Exact `i64` value-space identity | CURRENT | Fixed-width signed carrier; operations have separate exact identities. |
| `Bool` | KERNEL_SEMANTIC | W0/current | Yes | Yes | Boolean value-space identity | CURRENT | Proposition and proof remain distinct from Bool. |
| `Rational` | PURE_LOOM_LIBRARY | W5-RAT | Yes | Yes | Int, normalized AVS, checked status, Eq/Ord models | PLANNED | Exact normalized rational; never an IEEE float substitute. |
| `Unit` | KERNEL_SEMANTIC | Current | Yes | Yes | Terminal value-space identity | CURRENT | Target-independent terminal object. |
| `String` | PURE_LOOM_LIBRARY | W5-STRING | Yes | Yes | Managed UTF-8 carrier and runtime/FFI contract | PLANNED | Named managed carrier with runtime support, not a universal machine primitive. |
| historical runtime `Symbolic = String` | SUPERSEDED | None | No | No | Static term/proposition authority if restored | SUPERSEDED | Symbolic proof terms cannot be represented by runtime String identity. |
| `Pair<A,B>` | PURE_LOOM_LIBRARY | W2-AVS/STDLIB | Yes | Optional | Product semantics, rank-1 substitution, named AVS identity | PLANNED | Ordinary named finite AVS; not a pair opcode. |
| `Sum<A,B>` | KERNEL_SEMANTIC | W2-AVS surface | Yes | Yes | Coproduct, Inl/Inr/Case | CURRENT | Modern semantic form is Coproduct; named aliases may be library declarations. |
| `List<A>` | PURE_LOOM_LIBRARY | W3 | Yes | Optional | RecursiveSchemaIdentity, rank-1 substitution, recursive AVS | PLANNED | Must retain `1 + A × X` semantic schema independently of layout. |
| `Option<A>` | PURE_LOOM_LIBRARY | W2-AVS/STDLIB | Yes | Optional | Coproduct, constructor identity, rank-1 substitution | PLANNED | `None`/`Some` are declaration-owned constructors. |
| `Result<A,E>` | PURE_LOOM_LIBRARY | W2-AVS/STDLIB | Yes | Optional | Coproduct, constructor identity, rank-1 substitution | PLANNED | `Ok`/`Err` are declaration-owned constructors. |

### 2.2 Categorical program semantics (historical 9.3)

| Recovered name/category | Modern disposition | Target wave/profile | Source-visible | Compiler-recognized | Required upstream semantic machinery | Status | Rationale / historical note |
|---|---|---|---|---|---|---|---|
| `id` | KERNEL_SEMANTIC | Current | Usually derived | Yes | Identity morphism | CURRENT | Point-free semantic kernel form. |
| `compose` | KERNEL_SEMANTIC | Current | Usually derived | Yes | Composition | CURRENT | Ordered categorical composition. |
| `fanout` | KERNEL_SEMANTIC | Current | Usually derived | Yes | Product and usage/effect audits | CURRENT | Shared input does not authorize unlawful duplication. |
| `fst` | KERNEL_SEMANTIC | Current | Derived tuple/projection syntax | Yes | Product | CURRENT | Product projection. |
| `snd` | KERNEL_SEMANTIC | Current | Derived tuple/projection syntax | Yes | Product | CURRENT | Product projection. |
| historical `pair` combinator | DERIVED_SOURCE_FORM | W2 surface | Yes | Optional | Product construction/Fanout | PLANNED | Tuple construction elaborates to kernel product forms; no separate universal opcode required. |
| `curry` | KERNEL_SEMANTIC | Current | Usually derived | Yes | Callable/exponential, capture authority | CURRENT | Closure representation remains later physical authority. |
| `uncurry` | KERNEL_SEMANTIC | Current | Usually derived | Yes | Callable/exponential | CURRENT | Point-free structural form. |
| `eval` | KERNEL_SEMANTIC | Current | Ordinary application | Yes | Callable protocol and call authority | CURRENT | Application elaborates to Eval/static call forms. |
| `inl` | KERNEL_SEMANTIC | Current | Constructor syntax | Yes | Coproduct | CURRENT | Injection identity belongs to the semantic sum. |
| `inr` | KERNEL_SEMANTIC | Current | Constructor syntax | Yes | Coproduct | CURRENT | Injection identity belongs to the semantic sum. |
| `case` | KERNEL_SEMANTIC | W2 surface completion | Pattern matching | Yes | Coproduct, decision regions, patterns | CURRENT | Surface patterns elaborate to Case; full AVS surface remains W2. |
| `fix` | KERNEL_SEMANTIC | Current | Named recursion | Yes | Fix helper and CurrentClosure authority | CURRENT | Term recursion, not recursive data identity. |
| `select` | DERIVED_SOURCE_FORM | Current/internal | Conditionals | Yes, if retained canonically | Bool plus Case/decision region | CURRENT | Remains derived unless a concrete optimizer reason preserves `CatSelect`. |

### 2.3 Arithmetic, comparison, Boolean, and shifts (historical 9.4–9.5)

| Recovered name/category | Modern disposition | Target wave/profile | Source-visible | Compiler-recognized | Required upstream semantic machinery | Status | Rationale / historical note |
|---|---|---|---|---|---|---|---|
| `add` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Checked/wrapping/saturating exact IDs and EA record | CURRENT | Unqualified source default is checked; laws bind exact IDs. |
| `sub` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Checked/wrapping/saturating exact IDs and EA record | CURRENT | Historical generic inverse laws are not unconditional. |
| `mul` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Checked/wrapping/saturating exact IDs and EA record | CURRENT | Wrapping and checked algebra differ operationally. |
| `div` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Checked division identity and ordered failures | CURRENT | Zero and signed overflow are explicit status cases. |
| `mod` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Checked remainder identity | CURRENT | `MIN % -1 = 0`; zero divisor is status-partial. |
| `neg` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Checked/wrapping/saturating exact IDs | CURRENT | No unqualified post-W0 semantic identity. |
| `abs` | RUNTIME_INTRINSIC | Future exact-intrinsic extension | Yes | Yes | Exact overflow family and EA registry | PLANNED | Worthwhile candidate; must define checked/wrapping/saturating behavior where applicable. |
| `min` | RUNTIME_INTRINSIC | Future exact-intrinsic extension | Yes | Yes | Exact Int identity and EA registry | PLANNED | Addition must not pause W1-EA architecture. |
| `max` | RUNTIME_INTRINSIC | Future exact-intrinsic extension | Yes | Yes | Exact Int identity and EA registry | PLANNED | Addition must not pause W1-EA architecture. |
| generic `eq : A × A -> Bool` | MASTERGRAPH_THEORY | W4/W7 profiles | Model-selected | Yes | Eq theory/model/evidence and specialization | PLANNED | Built-in scalar equality may be intrinsic; arbitrary-A equality is not. |
| Int `lt` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Exact signed comparison identity | CURRENT | Scalar operation; generic ordering comes from Ord. |
| Int `gt` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Exact signed comparison identity | CURRENT | Scalar operation; generic ordering comes from Ord. |
| Int `le` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Exact signed comparison identity | CURRENT | Scalar operation; generic ordering comes from Ord. |
| Int `ge` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Exact signed comparison identity | CURRENT | Scalar operation; generic ordering comes from Ord. |
| Bool `and` | RUNTIME_INTRINSIC | Current | Yes | Yes | Exact Bool identity and EA record | CURRENT | Total scalar operation. |
| Bool `or` | RUNTIME_INTRINSIC | Current | Yes | Yes | Exact Bool identity and EA record | CURRENT | Total scalar operation. |
| Bool `xor` | RUNTIME_INTRINSIC | Future exact-intrinsic extension | Yes | Yes | Exact Bool identity and EA registry | PLANNED | Preserved candidate; not currently source-reachable. |
| Bool `not` | RUNTIME_INTRINSIC | Current | Yes | Yes | Exact Bool identity and EA record | CURRENT | Total scalar operation. |
| `shl` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Checked shift identity and bounds status | CURRENT | No hardware mask ambiguity. |
| `shr` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Checked arithmetic-right-shift identity | CURRENT | Count outside `0..=63` fails explicitly. |

### 2.4 Higher-order, List, Monad, and recursion schemes (historical 9.6–9.9)

| Recovered name/category | Modern disposition | Target wave/profile | Source-visible | Compiler-recognized | Required upstream semantic machinery | Status | Rationale / historical note |
|---|---|---|---|---|---|---|---|
| generic `map` | MASTERGRAPH_THEORY | W7-FCON | Model-selected | Optional | `F<_>`, Functor1 model/evidence | DEFERRED | Concrete Vector/List maps do not require generic constructor polymorphism. |
| List `fold` | PURE_LOOM_LIBRARY | W3-LIST-LIB | Yes | Optional | Recursive schema and List recursor | PLANNED | Right fold/catamorphism as ordinary definition. |
| List `foldl` | PURE_LOOM_LIBRARY | W3-LIST-LIB | Yes | Optional | Recursive schema, Iterate/tail usage authority | PLANNED | Modern spelling may be `fold_left`; not a kernel opcode. |
| List `filter` | PURE_LOOM_LIBRARY | W3-LIST-LIB | Yes | Optional | List constructors, callable effects/usage | PLANNED | Exact definition summary comes from callable topology. |
| `nil` | PURE_LOOM_LIBRARY | W3 | Yes | Yes | List declaration and constructor identity | PLANNED | Declaration-owned nullary constructor. |
| `cons` | PURE_LOOM_LIBRARY | W3 | Yes | Yes | List declaration, constructor schema, recursive position | PLANNED | Declaration-owned constructor; layout is separate. |
| List `reverse` | PURE_LOOM_LIBRARY | W3-LIST-LIB | Yes | Optional | List schema and tail-recursive library support | PLANNED | Ordinary library morphism. |
| List `concat` | PURE_LOOM_LIBRARY | W3-LIST-LIB | Yes | Optional | List schema and exact usage/failure summary | PLANNED | Modern spelling may be `append`; ordinary library morphism. |
| List `length` | PURE_LOOM_LIBRARY | W3-LIST-LIB | Yes | Optional | List recursor/fold and checked Int policy | PLANNED | Ordinary library morphism. |
| generic `pure` | MASTERGRAPH_THEORY | W7-FCON | Model-selected | Optional | `M<_>`, Monad1 model/evidence | DEFERRED | Never universally available for arbitrary syntactic `M`. |
| generic `bind` | MASTERGRAPH_THEORY | W7-FCON | Model-selected | Optional | `M<_>`, Monad1 model/evidence | DEFERRED | Theory-selected morphism, not magic application. |
| generic `join` | MASTERGRAPH_THEORY | W7-FCON | Model-selected | Optional | `M<_>`, Monad1 model/evidence | DEFERRED | Theory-selected morphism. |
| `cata` | PURE_LOOM_LIBRARY | W7-FCON | Yes | Optional | RecursiveSchemaIdentity, `F<_>`, Functor1/Foldable1 evidence | PLANNED | First-class library capability; may be optimizer-recognized. |
| `ana` | PURE_LOOM_LIBRARY | W7-FCON | Yes | Optional | Recursive/coinductive schema, `F<_>` evidence | PLANNED | Preserved; final-coalgebra/productivity authority needs specification. |
| `hylo` | PURE_LOOM_LIBRARY | W7-FCON | Yes | Yes, optionally | Cata/ana authority plus complete operational audits | PLANNED | Important certified fusion identity, not a dedicated opcode. |
| `para` | PURE_LOOM_LIBRARY | W7-FCON | Yes | Optional | RecursiveSchemaIdentity and fixed-constructor parameters | PLANNED | Preserves access to original recursive substructure. |
| `apo` | PURE_LOOM_LIBRARY | W7-FCON | Yes | Optional | Recursive/coinductive schema and fixed-constructor parameters | PLANNED | Early-termination unfold remains a first-class library capability. |

### 2.5 SIMD operations (historical 9.10)

| Recovered name/category | Modern disposition | Target wave/profile | Source-visible | Compiler-recognized | Required upstream semantic machinery | Status | Rationale / historical note |
|---|---|---|---|---|---|---|---|
| `vec_pack4` (`i32x4`) | TARGET_SPECIFIC | Future SIMD profile | Deferred | Yes | Portable lane semantics, target capability, fallback policy | DEFERRED | Historical hard-coded `i32` carrier is not a core Loom numeric foundation. |
| `vec_pack2` (`i64x2`) | TARGET_SPECIFIC | Future SIMD profile | Deferred | Yes | Portable lane semantics, target capability, fallback policy | DEFERRED | Preserve capability, not spelling/geometry. |
| `vec_splat` | TARGET_SPECIFIC | Future SIMD profile | Optional | Yes | Lane type, width, target and fallback contract | DEFERRED | Requires explicit portable semantics. |
| `vec_extract` | TARGET_SPECIFIC | Future SIMD profile | Optional | Yes | Lane/bounds semantics and target contract | DEFERRED | Bounds behavior must be exact. |
| `vec_add4/2` | TARGET_SPECIFIC | Future SIMD profile | Optional | Yes | Exact scalar arithmetic family plus lane semantics | DEFERRED | Vector arithmetic inherits exact checked/wrapping/saturating identity. |
| `vec_sub4/2` | TARGET_SPECIFIC | Future SIMD profile | Optional | Yes | Exact scalar arithmetic family plus lane semantics | DEFERRED | No host-SIMD semantic defaults. |
| `vec_mul4/2` | TARGET_SPECIFIC | Future SIMD profile | Optional | Yes | Exact scalar arithmetic family plus lane semantics | DEFERRED | No host-SIMD semantic defaults. |
| `vec_hadd4/2` | TARGET_SPECIFIC | Future SIMD profile | Optional | Yes | Ordered/reassociated reduction evidence | DEFERRED | Horizontal reduction must preserve exact overflow/order semantics. |
| `vec_map4/2` | TARGET_SPECIFIC | Future SIMD profile | Optional | Yes | Vectorization certificate and scalar fallback | DEFERRED | Recognition of map does not redefine library map. |
| `vec_fold4/2` | TARGET_SPECIFIC | Future SIMD profile | Optional | Yes | Vectorization/reassociation evidence and scalar fallback | DEFERRED | Only evidence-authorized fold vectorization is valid. |

### 2.6 Algebraic laws (historical 9.11)

| Recovered name/category | Modern disposition | Target wave/profile | Source-visible | Compiler-recognized | Required upstream semantic machinery | Status | Rationale / historical note |
|---|---|---|---|---|---|---|---|
| Associative law | OPTIMIZER_RECOGNIZED | W1-OPT/W4 | Via theory/evidence | Yes | Exact operation identity, proposition, accepted evidence | PLANNED | Current wrapping evidence is bounded; checked arithmetic is not generically associative operationally. |
| Identity law | OPTIMIZER_RECOGNIZED | W1-OPT/W4 | Via theory/evidence | Yes | Exact model operation and evidence | PLANNED | Never inferred from literal shape alone. |
| Commutative law | OPTIMIZER_RECOGNIZED | W1-OPT/W4 | Via theory/evidence | Yes | Exact operation/effect/failure/usage evidence | PLANNED | Reordering must preserve operational observations. |
| Distributive law | OPTIMIZER_RECOGNIZED | W1-OPT/W4 | Via theory/evidence | Yes | Exact paired operations and evidence | PLANNED | Historical unconditional arithmetic rewrite is superseded. |
| Inverse law | OPTIMIZER_RECOGNIZED | W1-OPT/W4 | Via theory/evidence | Yes | Exact carrier/operation/status semantics | PLANNED | `a-a=0` cannot ignore checked/resource behavior. |
| Functor Identity | OPTIMIZER_RECOGNIZED | W7-FCON | Via theory/evidence | Yes | Functor1 model and exact map identity | PLANNED | Applies to a selected model only. |
| Functor Composition | OPTIMIZER_RECOGNIZED | W7-FCON | Via theory/evidence | Yes | Functor1 model plus effect/failure/resource/usage audits | PLANNED | Fusion is certified, not unconditional. |
| Monad Left Identity | OPTIMIZER_RECOGNIZED | W7-FCON | Via theory/evidence | Yes | Monad1 model and exact pure/bind identities | PLANNED | Historical universal rewrite is superseded. |
| Monad Right Identity | OPTIMIZER_RECOGNIZED | W7-FCON | Via theory/evidence | Yes | Monad1 model and exact pure/bind identities | PLANNED | Historical universal rewrite is superseded. |

### 2.7 Mathematical, research, and categorical structures (historical 9.12–9.14)

| Recovered name/category | Modern disposition | Target wave/profile | Source-visible | Compiler-recognized | Required upstream semantic machinery | Status | Rationale / historical note |
|---|---|---|---|---|---|---|---|
| `Monoid` contract | MASTERGRAPH_THEORY | W4 bridge | Yes | Yes | Theory, model, law, evidence, selected operations | PLANNED | MG fixture substrate exists; compiler selection remains controlled. |
| `Eq` contract | MASTERGRAPH_THEORY | W4 bridge | Yes | Yes | Theory/model/evidence and specialization | PLANNED | Arbitrary-A equality is model-selected. |
| `Ord` contract | MASTERGRAPH_THEORY | W4 bridge | Yes | Yes | Theory/model/evidence and total-order laws | PLANNED | Built-in scalar compares remain separate intrinsics. |
| `Functor` contract | MASTERGRAPH_THEORY | W7-FCON | Yes | Yes | Fixed-constructor parameters and Functor1 evidence | DEFERRED | Concrete maps exist earlier without generic `F<_>`. |
| `Greedoid<E>` | RESEARCH_ONLY | Future MAE/SRE/LoomLab V2 | Domain API | No ordinary compiler dependency | Versioned research contract | DEFERRED | Domain structure, not language kernel. |
| `Antimatroid<E>` | RESEARCH_ONLY | Future MAE/SRE/LoomLab V2 | Domain API | No ordinary compiler dependency | Greedoid/domain evidence | DEFERRED | Domain structure, not language kernel. |
| `Matroid<E>` | RESEARCH_ONLY | Future MAE/SRE/LoomLab V2 | Domain API | No ordinary compiler dependency | Domain theory and evidence | DEFERRED | Domain structure, not language kernel. |
| `PartitionMatroid<E>` | RESEARCH_ONLY | Future MAE/SRE/LoomLab V2 | Domain API | No ordinary compiler dependency | Matroid/domain implementation | DEFERRED | Domain implementation, not a primitive. |
| `Category` structure | MASTERGRAPH_THEORY | W4/W7 | Semantic API | Optional | Objects, morphisms, laws, evidence | PLANNED | Mathematical authority, not runtime structure by default. |
| categorical `Functor` structure | MASTERGRAPH_THEORY | W4/W7 | Semantic API | Optional | Category maps and preservation evidence | PLANNED | Distinct from a universal map opcode. |
| `NaturalTransformation` | MASTERGRAPH_THEORY | W4/W7 | Semantic API | Optional | Functor identities and naturality evidence | PLANNED | Semantic mathematical structure. |

## 3. Modern hooks required by the recovered capability set

These rows were not separate entries in the old 9.1–9.14 tables, but the
modern architecture must expose them so recovered capabilities can be restored
without later identity redesign.

| Modern hook | Modern disposition | Target wave/profile | Source-visible | Compiler-recognized | Required upstream semantic machinery | Status | Rationale |
|---|---|---|---|---|---|---|---|
| `Never` / initial uninhabited space | KERNEL_SEMANTIC | W7-NEVER or earlier | Yes | Yes | Initial object and witnessed unreachable elimination | PLANNED | No-runtime-representation semantic foundation. |
| `Product` | KERNEL_SEMANTIC | Current | Derived syntax | Yes | Binary association-preserving value-space expression | CURRENT | Foundation underlying Pair/tuples. |
| `Coproduct` | KERNEL_SEMANTIC | Current/W2 surface | Derived syntax | Yes | Injections and Case | CURRENT | Foundation underlying Sum/Option/Result. |
| `Callable` / exponential | KERNEL_SEMANTIC | Current | Application/lambda syntax | Yes | Callable protocol, capture, usage authority | CURRENT | Semantic callable identity is separate from physical closure layout. |
| `CurrentClosure` | KERNEL_SEMANTIC | Current | Named recursion elaboration | Yes | Fix helper and environment authority | CURRENT | Exact recursive callable under execution. |
| `Iterate` | KERNEL_SEMANTIC | Current | Loop/tail-recursive forms | Yes | Finite symbolic loop audits and ownership rotation | CURRENT | Term iteration, not recursive data schema. |
| built-in scalar equality/order | RUNTIME_INTRINSIC | Current | Yes | Yes | Exact carrier-specific IDs and EA records | CURRENT | Kept distinct from Eq/Ord model operations. |
| `Char` | PURE_LOOM_LIBRARY | W5-STRING | Yes | Yes | Unicode scalar validity and String integration | PLANNED | No implicit normalization. |
| continued-fraction `Real` | PURE_LOOM_LIBRARY | W7-REAL | Yes | Optional | Productive streams/transforms, convergence/resource evidence | PLANNED | No IEEE floating-point foundation. |
| static symbolic terms/propositions | STATIC_ONLY | W4+/future proof profile | No runtime carrier by default | Yes | Structured terms, propositions, evidence, provenance | DEFERRED | Law/proof infrastructure replaces historical runtime String. |
| typed metaprogramming | STATIC_ONLY | Future explicit profile | Yes, staged | Yes | `Code<A>`, hygiene, quote/splice, phase/resource authority | DEFERRED | Recursion schemes are useful tools for it, not the system itself. |

## 4. Coverage and wave invariants

The recovered master-reference coverage is exact:

| Historical section | Recovered rows | Matrix rows |
|---|---:|---:|
| 9.1 Data primitives | 6 | 6 |
| 9.2 Composite types | 5 | 5 |
| 9.3 Categorical combinators | 14 | 14 |
| 9.4 Arithmetic/comparison | 14 | 14 |
| 9.5 Boolean/bitwise | 6 | 6 |
| 9.6 Higher-order | 4 | 4 |
| 9.7 List operations | 5 | 5 |
| 9.8 Monad operations | 3 | 3 |
| 9.9 Recursion schemes | 5 | 5 |
| 9.10 SIMD rows | 10 | 10 |
| 9.11 Algebraic laws | 9 | 9 |
| 9.12 Mathematical contracts | 4 | 4 |
| 9.13 Discovery structures | 4 | 4 |
| 9.14 Categorical structures | 3 | 3 |
| **Total recovered rows** | **92** | **92** |

The matrix does not change Wave order. Within Wave 1, W1-CM-T traversal
candidate recovery is the immediate bounded prerequisite exposed by EA-3C-R1;
W1-EA then resumes after its local-facts checkpoint, followed by W1-UL and
W1-OPT. Generic recursion schemes remain planned first-class user/library
capabilities in W7, enabled by W3 recursive-schema identity and W7
fixed-constructor parameters. SIMD and research systems remain deferred and do
not enter the ordinary compiler dependency graph.
