# Loom Primitive Restoration Matrix

**Version:** 0.2-draft.3
**Date:** 2026-09-07
**Status:** PROPOSED SUCCESSOR recovery disposition; not adopted authority
**Proposed parents:** target v0.4.0-draft.5 and roadmap v0.3-draft.3; installed v0.3.2 authority remains unchanged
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

This successor preserves every recovered capability row from v0.1. Its row counts are checked against that exact predecessor matrix, not a new forensic audit of the lost machine. Historical implementation evidence must not be downgraded to merely planned because a current source vertical is absent.

The columns are deliberately separate:

- **Modern disposition / source-visible / compiler-recognized / upstream machinery** describe the proposed modern placement and target capability, not a fresh execution claim.
- **Legacy planning status** preserves v0.1's planning judgment. RECORDED_AUTHORITY_ONLY replaces its ambiguous CURRENT label, which meant present in authority rather than proved source-to-native.
- **Successor implementation evidence** is UNVERIFIED_AT_SUCCESSOR for these rows until source-bound tests and scope are reconciled; it does not say historically unimplemented.
- A preserved PLANNED/DEFERRED/SUPERSEDED disposition remains a design/recovery judgment. Superseded architecture does not erase useful historical tests or behavior.

Source visibility, compiler recognition, declaration authority, admitted production reachability, and successful execution are distinct. An optimizer recognizing a library declaration does not turn it into a primitive. The separate successor conformance migration inventory governs new-version implementation claims.

## 2. Recovered inventory dispositions

### 2.1 Data and value-space constructions (historical 9.1–9.2)

| Recovered name/category | Modern disposition | Target wave/profile | Source-visible | Compiler-recognized | Required upstream semantic machinery | Legacy planning status | Successor implementation evidence | Rationale / historical note |
|---|---|---|---|---|---|---|---|---|
| `Int` | KERNEL_SEMANTIC | W0/current | Yes | Yes | Exact `i64` value-space identity | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Fixed-width signed carrier; operations have separate exact identities. |
| `Bool` | KERNEL_SEMANTIC | W0/current | Yes | Yes | Boolean value-space identity | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Proposition and proof remain distinct from Bool. |
| `Rational` | PURE_LOOM_LIBRARY | W5-RAT | Yes | Yes | Int, named normalized AVS (W2-AVS), checked status, local static Eq/Ord models (W2-ALG) | PLANNED | UNVERIFIED_AT_SUCCESSOR | Exact normalized rational; never an IEEE float substitute. |
| `Unit` | KERNEL_SEMANTIC | Current | Yes | Yes | Terminal value-space identity | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Target-independent terminal object. |
| `String` | PURE_LOOM_LIBRARY | W5-STRING | Yes | Yes | Managed UTF-8 carrier and runtime/FFI contract | PLANNED | UNVERIFIED_AT_SUCCESSOR | Named managed carrier with runtime support, not a universal machine primitive. |
| historical runtime `Symbolic = String` | SUPERSEDED | None | No | No | Static term/proposition authority if restored | SUPERSEDED | UNVERIFIED_AT_SUCCESSOR | Symbolic proof terms cannot be represented by runtime String identity. |
| `Pair<A,B>` | PURE_LOOM_LIBRARY | W2-AVS/STDLIB | Yes | Optional | Product semantics, rank-1 substitution, named AVS identity | PLANNED | UNVERIFIED_AT_SUCCESSOR | Ordinary named finite AVS; not a pair opcode. |
| `Sum<A,B>` | KERNEL_SEMANTIC | W2-AVS surface | Yes | Yes | Coproduct, Inl/Inr/Case | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Modern semantic form is Coproduct; named aliases may be library declarations. |
| `List<A>` | PURE_LOOM_LIBRARY | W3 | Yes | Optional | RecursiveSchemaIdentity, rank-1 substitution, recursive AVS | PLANNED | UNVERIFIED_AT_SUCCESSOR | Must retain `1 + A × X` semantic schema independently of layout. |
| `Option<A>` | PURE_LOOM_LIBRARY | W2-AVS/STDLIB | Yes | Optional | Coproduct, constructor identity, rank-1 substitution | PLANNED | UNVERIFIED_AT_SUCCESSOR | `None`/`Some` are declaration-owned constructors. |
| `Result<A,E>` | PURE_LOOM_LIBRARY | W2-AVS/STDLIB | Yes | Optional | Coproduct, constructor identity, rank-1 substitution | PLANNED | UNVERIFIED_AT_SUCCESSOR | `Ok`/`Err` are declaration-owned constructors. |

### 2.2 Categorical program semantics (historical 9.3)

| Recovered name/category | Modern disposition | Target wave/profile | Source-visible | Compiler-recognized | Required upstream semantic machinery | Legacy planning status | Successor implementation evidence | Rationale / historical note |
|---|---|---|---|---|---|---|---|---|
| `id` | KERNEL_SEMANTIC | Current | Usually derived | Yes | Identity morphism | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Point-free semantic kernel form. |
| `compose` | KERNEL_SEMANTIC | Current | Usually derived | Yes | Composition | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Ordered categorical composition. |
| `fanout` | KERNEL_SEMANTIC | Current | Usually derived | Yes | Product and usage/effect audits | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Shared input does not authorize unlawful duplication. |
| `fst` | KERNEL_SEMANTIC | Current | Derived tuple/projection syntax | Yes | Product | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Product projection. |
| `snd` | KERNEL_SEMANTIC | Current | Derived tuple/projection syntax | Yes | Product | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Product projection. |
| historical `pair` combinator | DERIVED_SOURCE_FORM | W2 surface | Yes | Optional | Product construction/Fanout | PLANNED | UNVERIFIED_AT_SUCCESSOR | Tuple construction elaborates to kernel product forms; no separate universal opcode required. |
| `curry` | KERNEL_SEMANTIC | Current | Usually derived | Yes | Callable/exponential, capture authority | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Closure representation remains later physical authority. |
| `uncurry` | KERNEL_SEMANTIC | Current | Usually derived | Yes | Callable/exponential | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Point-free structural form. |
| `eval` | KERNEL_SEMANTIC | Current | Ordinary application | Yes | Callable protocol and call authority | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Application elaborates to Eval/static call forms. |
| `inl` | KERNEL_SEMANTIC | Current | Constructor syntax | Yes | Coproduct | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Injection identity belongs to the semantic sum. |
| `inr` | KERNEL_SEMANTIC | Current | Constructor syntax | Yes | Coproduct | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Injection identity belongs to the semantic sum. |
| `case` | KERNEL_SEMANTIC | W2 surface completion | Pattern matching | Yes | Coproduct, decision regions, patterns | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Surface patterns elaborate to Case; full AVS surface remains W2. |
| `fix` | KERNEL_SEMANTIC | Current | Named recursion | Yes | Fix helper and CurrentClosure authority | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Term recursion, not recursive data identity. |
| `select` | DERIVED_SOURCE_FORM | Current/internal | Conditionals | Yes, if retained canonically | Bool plus Case/decision region | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Remains derived unless a concrete optimizer reason preserves `CatSelect`. |

### 2.3 Arithmetic, comparison, Boolean, and shifts (historical 9.4–9.5)

| Recovered name/category | Modern disposition | Target wave/profile | Source-visible | Compiler-recognized | Required upstream semantic machinery | Legacy planning status | Successor implementation evidence | Rationale / historical note |
|---|---|---|---|---|---|---|---|---|
| `add` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Checked/wrapping/saturating exact IDs and EA record | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Unqualified source default is checked; laws bind exact IDs. |
| `sub` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Checked/wrapping/saturating exact IDs and EA record | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Historical generic inverse laws are not unconditional. |
| `mul` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Checked/wrapping/saturating exact IDs and EA record | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Wrapping and checked algebra differ operationally. |
| `div` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Checked division identity and ordered failures | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Zero and signed overflow are explicit status cases. |
| `mod` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Checked remainder identity | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | `MIN % -1 = 0`; zero divisor is status-partial. |
| `neg` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Checked/wrapping/saturating exact IDs | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | No unqualified post-W0 semantic identity. |
| `abs` | RUNTIME_INTRINSIC | Future exact-intrinsic extension | Yes | Yes | Exact overflow family and EA registry | PLANNED | UNVERIFIED_AT_SUCCESSOR | Worthwhile candidate; must define checked/wrapping/saturating behavior where applicable. |
| `min` | RUNTIME_INTRINSIC | Future exact-intrinsic extension | Yes | Yes | Exact Int identity and EA registry | PLANNED | UNVERIFIED_AT_SUCCESSOR | Addition must not pause W1-EA architecture. |
| `max` | RUNTIME_INTRINSIC | Future exact-intrinsic extension | Yes | Yes | Exact Int identity and EA registry | PLANNED | UNVERIFIED_AT_SUCCESSOR | Addition must not pause W1-EA architecture. |
| generic `eq : A × A -> Bool` | MASTERGRAPH_THEORY | W2-ALG local; W4 imported; W7 constructor variants | Model-selected | Yes | Eq theory/model/evidence and specialization | PLANNED | UNVERIFIED_AT_SUCCESSOR | Built-in scalar equality may be intrinsic; arbitrary-A equality is not. |
| Int `lt` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Exact signed comparison identity | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Scalar operation; generic ordering comes from Ord. |
| Int `gt` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Exact signed comparison identity | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Scalar operation; generic ordering comes from Ord. |
| Int `le` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Exact signed comparison identity | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Scalar operation; generic ordering comes from Ord. |
| Int `ge` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Exact signed comparison identity | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Scalar operation; generic ordering comes from Ord. |
| Bool `and` | RUNTIME_INTRINSIC | Current | Yes | Yes | Exact Bool identity and EA record | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Total scalar operation. |
| Bool `or` | RUNTIME_INTRINSIC | Current | Yes | Yes | Exact Bool identity and EA record | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Total scalar operation. |
| Bool `xor` | RUNTIME_INTRINSIC | Future exact-intrinsic extension | Yes | Yes | Exact Bool identity and EA registry | PLANNED | UNVERIFIED_AT_SUCCESSOR | Preserved candidate; not currently source-reachable. |
| Bool `not` | RUNTIME_INTRINSIC | Current | Yes | Yes | Exact Bool identity and EA record | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Total scalar operation. |
| `shl` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Checked shift identity and bounds status | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | No hardware mask ambiguity. |
| `shr` | RUNTIME_INTRINSIC | W0/current | Yes | Yes | Checked arithmetic-right-shift identity | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Count outside `0..=63` fails explicitly. |

### 2.4 Higher-order, List, Monad, and recursion schemes (historical 9.6–9.9)

| Recovered name/category | Modern disposition | Target wave/profile | Source-visible | Compiler-recognized | Required upstream semantic machinery | Legacy planning status | Successor implementation evidence | Rationale / historical note |
|---|---|---|---|---|---|---|---|---|
| generic `map` | MASTERGRAPH_THEORY | W7-FCON | Model-selected | Optional | `F<_>`, Functor1 model/evidence | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Concrete Vector/List maps do not require generic constructor polymorphism. |
| List `fold` | PURE_LOOM_LIBRARY | W3-LIST-LIB | Yes | Optional | Recursive schema and List recursor | PLANNED | UNVERIFIED_AT_SUCCESSOR | Right fold/catamorphism as ordinary definition. |
| List `foldl` | PURE_LOOM_LIBRARY | W3-LIST-LIB | Yes | Optional | Recursive schema, Iterate/tail usage authority | PLANNED | UNVERIFIED_AT_SUCCESSOR | Modern spelling may be `fold_left`; not a kernel opcode. |
| List `filter` | PURE_LOOM_LIBRARY | W3-LIST-LIB | Yes | Optional | List constructors, callable effects/usage | PLANNED | UNVERIFIED_AT_SUCCESSOR | Exact definition summary comes from callable topology. |
| `nil` | PURE_LOOM_LIBRARY | W3 | Yes | Yes | List declaration and constructor identity | PLANNED | UNVERIFIED_AT_SUCCESSOR | Declaration-owned nullary constructor. |
| `cons` | PURE_LOOM_LIBRARY | W3 | Yes | Yes | List declaration, constructor schema, recursive position | PLANNED | UNVERIFIED_AT_SUCCESSOR | Declaration-owned constructor; layout is separate. |
| List `reverse` | PURE_LOOM_LIBRARY | W3-LIST-LIB | Yes | Optional | List schema and tail-recursive library support | PLANNED | UNVERIFIED_AT_SUCCESSOR | Ordinary library morphism. |
| List `concat` | PURE_LOOM_LIBRARY | W3-LIST-LIB | Yes | Optional | List schema and exact usage/failure summary | PLANNED | UNVERIFIED_AT_SUCCESSOR | Modern spelling may be `append`; ordinary library morphism. |
| List `length` | PURE_LOOM_LIBRARY | W3-LIST-LIB | Yes | Optional | List recursor/fold and checked Int policy | PLANNED | UNVERIFIED_AT_SUCCESSOR | Ordinary library morphism. |
| generic `pure` | MASTERGRAPH_THEORY | W7-FCON | Model-selected | Optional | `M<_>`, Monad1 model/evidence | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Never universally available for arbitrary syntactic `M`. |
| generic `bind` | MASTERGRAPH_THEORY | W7-FCON | Model-selected | Optional | `M<_>`, Monad1 model/evidence | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Theory-selected morphism, not magic application. |
| generic `join` | MASTERGRAPH_THEORY | W7-FCON | Model-selected | Optional | `M<_>`, Monad1 model/evidence | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Theory-selected morphism. |
| `cata` | PURE_LOOM_LIBRARY | W7-RECURSION; generic variants also W7-FCON | Yes | Optional | RecursiveSchemaIdentity, `F<_>`, Functor1/Foldable1 evidence | PLANNED | UNVERIFIED_AT_SUCCESSOR | First-class library capability; may be optimizer-recognized. |
| `ana` | PURE_LOOM_LIBRARY | W7-RECURSION; generic variants also W7-FCON | Yes | Optional | Recursive/coinductive schema, `F<_>` evidence | PLANNED | UNVERIFIED_AT_SUCCESSOR | Preserved; final-coalgebra/productivity authority needs specification. |
| `hylo` | PURE_LOOM_LIBRARY | W7-RECURSION; generic variants also W7-FCON | Yes | Yes, optionally | Cata/ana authority plus complete operational audits | PLANNED | UNVERIFIED_AT_SUCCESSOR | Important certified fusion identity, not a dedicated opcode. |
| `para` | PURE_LOOM_LIBRARY | W7-RECURSION; generic variants also W7-FCON | Yes | Optional | RecursiveSchemaIdentity and fixed-constructor parameters | PLANNED | UNVERIFIED_AT_SUCCESSOR | Preserves access to original recursive substructure. |
| `apo` | PURE_LOOM_LIBRARY | W7-RECURSION; generic variants also W7-FCON | Yes | Optional | Recursive/coinductive schema and fixed-constructor parameters | PLANNED | UNVERIFIED_AT_SUCCESSOR | Early-termination unfold remains a first-class library capability. |

### 2.5 SIMD operations (historical 9.10)

| Recovered name/category | Modern disposition | Target wave/profile | Source-visible | Compiler-recognized | Required upstream semantic machinery | Legacy planning status | Successor implementation evidence | Rationale / historical note |
|---|---|---|---|---|---|---|---|---|
| `vec_pack4` (`i32x4`) | TARGET_SPECIFIC | Future SIMD profile | Deferred | Yes | Portable lane semantics, target capability, fallback policy | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Historical hard-coded `i32` carrier is not a core Loom numeric foundation. |
| `vec_pack2` (`i64x2`) | TARGET_SPECIFIC | Future SIMD profile | Deferred | Yes | Portable lane semantics, target capability, fallback policy | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Preserve capability, not spelling/geometry. |
| `vec_splat` | TARGET_SPECIFIC | Future SIMD profile | Optional | Yes | Lane type, width, target and fallback contract | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Requires explicit portable semantics. |
| `vec_extract` | TARGET_SPECIFIC | Future SIMD profile | Optional | Yes | Lane/bounds semantics and target contract | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Bounds behavior must be exact. |
| `vec_add4/2` | TARGET_SPECIFIC | Future SIMD profile | Optional | Yes | Exact scalar arithmetic family plus lane semantics | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Vector arithmetic inherits exact checked/wrapping/saturating identity. |
| `vec_sub4/2` | TARGET_SPECIFIC | Future SIMD profile | Optional | Yes | Exact scalar arithmetic family plus lane semantics | DEFERRED | UNVERIFIED_AT_SUCCESSOR | No host-SIMD semantic defaults. |
| `vec_mul4/2` | TARGET_SPECIFIC | Future SIMD profile | Optional | Yes | Exact scalar arithmetic family plus lane semantics | DEFERRED | UNVERIFIED_AT_SUCCESSOR | No host-SIMD semantic defaults. |
| `vec_hadd4/2` | TARGET_SPECIFIC | Future SIMD profile | Optional | Yes | Ordered/reassociated reduction evidence | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Horizontal reduction must preserve exact overflow/order semantics. |
| `vec_map4/2` | TARGET_SPECIFIC | Future SIMD profile | Optional | Yes | Vectorization certificate and scalar fallback | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Recognition of map does not redefine library map. |
| `vec_fold4/2` | TARGET_SPECIFIC | Future SIMD profile | Optional | Yes | Vectorization/reassociation evidence and scalar fallback | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Only evidence-authorized fold vectorization is valid. |

### 2.6 Algebraic laws (historical 9.11)

| Recovered name/category | Modern disposition | Target wave/profile | Source-visible | Compiler-recognized | Required upstream semantic machinery | Legacy planning status | Successor implementation evidence | Rationale / historical note |
|---|---|---|---|---|---|---|---|---|
| Associative law | OPTIMIZER_RECOGNIZED | W1-OPT/W4 | Via theory/evidence | Yes | Exact operation identity, proposition, accepted evidence | PLANNED | UNVERIFIED_AT_SUCCESSOR | Current wrapping evidence is bounded; checked arithmetic is not generically associative operationally. |
| Identity law | OPTIMIZER_RECOGNIZED | W1-OPT/W4 | Via theory/evidence | Yes | Exact model operation and evidence | PLANNED | UNVERIFIED_AT_SUCCESSOR | Never inferred from literal shape alone. |
| Commutative law | OPTIMIZER_RECOGNIZED | W1-OPT/W4 | Via theory/evidence | Yes | Exact operation/effect/failure/usage evidence | PLANNED | UNVERIFIED_AT_SUCCESSOR | Reordering must preserve operational observations. |
| Distributive law | OPTIMIZER_RECOGNIZED | W1-OPT/W4 | Via theory/evidence | Yes | Exact paired operations and evidence | PLANNED | UNVERIFIED_AT_SUCCESSOR | Historical unconditional arithmetic rewrite is superseded. |
| Inverse law | OPTIMIZER_RECOGNIZED | W1-OPT/W4 | Via theory/evidence | Yes | Exact carrier/operation/status semantics | PLANNED | UNVERIFIED_AT_SUCCESSOR | `a-a=0` cannot ignore checked/resource behavior. |
| Functor Identity | OPTIMIZER_RECOGNIZED | W7-FCON | Via theory/evidence | Yes | Functor1 model and exact map identity | PLANNED | UNVERIFIED_AT_SUCCESSOR | Applies to a selected model only. |
| Functor Composition | OPTIMIZER_RECOGNIZED | W7-FCON | Via theory/evidence | Yes | Functor1 model plus effect/failure/resource/usage audits | PLANNED | UNVERIFIED_AT_SUCCESSOR | Fusion is certified, not unconditional. |
| Monad Left Identity | OPTIMIZER_RECOGNIZED | W7-FCON | Via theory/evidence | Yes | Monad1 model and exact pure/bind identities | PLANNED | UNVERIFIED_AT_SUCCESSOR | Historical universal rewrite is superseded. |
| Monad Right Identity | OPTIMIZER_RECOGNIZED | W7-FCON | Via theory/evidence | Yes | Monad1 model and exact pure/bind identities | PLANNED | UNVERIFIED_AT_SUCCESSOR | Historical universal rewrite is superseded. |

### 2.7 Mathematical, research, and categorical structures (historical 9.12–9.14)

| Recovered name/category | Modern disposition | Target wave/profile | Source-visible | Compiler-recognized | Required upstream semantic machinery | Legacy planning status | Successor implementation evidence | Rationale / historical note |
|---|---|---|---|---|---|---|---|---|
| `Monoid` contract | MASTERGRAPH_THEORY | W2-ALG local; W4-MG-BRIDGE imported | Yes | Yes | Theory, model, law, evidence, selected operations | PLANNED | UNVERIFIED_AT_SUCCESSOR | MG fixture substrate exists; compiler selection remains controlled. |
| `Eq` contract | MASTERGRAPH_THEORY | W2-ALG local; W4-MG-BRIDGE imported | Yes | Yes | Theory/model/evidence and specialization | PLANNED | UNVERIFIED_AT_SUCCESSOR | Arbitrary-A equality is model-selected. |
| `Ord` contract | MASTERGRAPH_THEORY | W2-ALG local; W4-MG-BRIDGE imported | Yes | Yes | Theory/model/evidence and total-order laws | PLANNED | UNVERIFIED_AT_SUCCESSOR | Built-in scalar compares remain separate intrinsics. |
| `Functor` contract | MASTERGRAPH_THEORY | W7-FCON | Yes | Yes | Fixed-constructor parameters and Functor1 evidence | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Concrete maps exist earlier without generic `F<_>`. |
| `Greedoid<E>` | RESEARCH_ONLY | Future MAE/SRE/LoomLab V2 | Domain API | No ordinary compiler dependency | Versioned research contract | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Domain structure, not language kernel. |
| `Antimatroid<E>` | RESEARCH_ONLY | Future MAE/SRE/LoomLab V2 | Domain API | No ordinary compiler dependency | Greedoid/domain evidence | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Domain structure, not language kernel. |
| `Matroid<E>` | RESEARCH_ONLY | Future MAE/SRE/LoomLab V2 | Domain API | No ordinary compiler dependency | Domain theory and evidence | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Domain structure, not language kernel. |
| `PartitionMatroid<E>` | RESEARCH_ONLY | Future MAE/SRE/LoomLab V2 | Domain API | No ordinary compiler dependency | Matroid/domain implementation | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Domain implementation, not a primitive. |
| `Category` structure | MASTERGRAPH_THEORY | W4/W7 | Semantic API | Optional | Objects, morphisms, laws, evidence | PLANNED | UNVERIFIED_AT_SUCCESSOR | Mathematical authority, not runtime structure by default. |
| categorical `Functor` structure | MASTERGRAPH_THEORY | W4/W7 | Semantic API | Optional | Category maps and preservation evidence | PLANNED | UNVERIFIED_AT_SUCCESSOR | Distinct from a universal map opcode. |
| `NaturalTransformation` | MASTERGRAPH_THEORY | W4/W7 | Semantic API | Optional | Functor identities and naturality evidence | PLANNED | UNVERIFIED_AT_SUCCESSOR | Semantic mathematical structure. |

## 3. Modern hooks required by the recovered capability set

These rows were not separate entries in the old 9.1–9.14 tables, but the
modern architecture must expose them so recovered capabilities can be restored
without later identity redesign.

| Modern hook | Modern disposition | Target wave/profile | Source-visible | Compiler-recognized | Required upstream semantic machinery | Legacy planning status | Successor implementation evidence | Rationale |
|---|---|---|---|---|---|---|---|---|
| `Never` / initial uninhabited space | KERNEL_SEMANTIC | W7-NEVER or earlier | Yes | Yes | Initial object and witnessed unreachable elimination | PLANNED | UNVERIFIED_AT_SUCCESSOR | No-runtime-representation semantic foundation. |
| `Product` | KERNEL_SEMANTIC | Current | Derived syntax | Yes | Binary association-preserving value-space expression | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Foundation underlying Pair/tuples. |
| `Coproduct` | KERNEL_SEMANTIC | Current/W2 surface | Derived syntax | Yes | Injections and Case | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Foundation underlying Sum/Option/Result. |
| `Callable` / exponential | KERNEL_SEMANTIC | Current | Application/lambda syntax | Yes | Callable protocol, capture, usage authority | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Semantic callable identity is separate from physical closure layout. |
| `CurrentClosure` | KERNEL_SEMANTIC | Current | Named recursion elaboration | Yes | Exact enclosing recursive callable and validated environment authority; not only Fix helpers | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Exact recursive callable under execution. |
| `Iterate` | KERNEL_SEMANTIC | Current | Loop/tail-recursive forms | Yes | Finite symbolic loop audits and ownership rotation | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Term iteration, not recursive data schema. |
| built-in scalar equality/order | RUNTIME_INTRINSIC | Current | Yes | Yes | Exact carrier-specific IDs and EA records | RECORDED_AUTHORITY_ONLY | UNVERIFIED_AT_SUCCESSOR | Kept distinct from Eq/Ord model operations. |
| `Char` | PURE_LOOM_LIBRARY | W5-STRING | Yes | Yes | Unicode scalar validity and String integration | PLANNED | UNVERIFIED_AT_SUCCESSOR | No implicit normalization. |
| continued-fraction `Real` | PURE_LOOM_LIBRARY | W7-REAL | Yes | Optional | Productive streams/transforms, convergence/resource evidence | PLANNED | UNVERIFIED_AT_SUCCESSOR | No IEEE floating-point foundation. |
| static symbolic terms/propositions | STATIC_ONLY | W4+/future proof profile | No runtime carrier by default | Yes | Structured terms, propositions, evidence, provenance | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Law/proof infrastructure replaces historical runtime String. |
| typed metaprogramming | STATIC_ONLY | Future explicit profile | Yes, staged | Yes | `Code<A>`, hygiene, quote/splice, phase/resource authority | DEFERRED | UNVERIFIED_AT_SUCCESSOR | Recursion schemes are useful tools for it, not the system itself. |

## 4. Coverage and wave invariants

The predecessor v0.1 records the following historical coverage. This task verifies row preservation against that matrix; it does not independently recertify the historical master-reference census:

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

## 5. Successor sequencing and identity corrections

The successor roadmap preserves broad Wave priority while separating Foundation, full Public Language, and optimizer-demonstration claims. The active implementation lane is private I2-P-A R1; W1-CM-T is not reintroduced as an unimplemented prerequisite. Finish existing bounded work before separately authorizing atomic V5/EffectAudit migration and real UsageLinearity.

Each of cata, ana, hylo, para and apo remains individually tracked above. A separate recursion-scheme subprofile selects mandatory operations, carriers and termination/productivity/usage contracts. No unrelated Rational/Real feature depends on all five schemes. Generic constructor-parametric versions require W7-FCON; concrete carrier-specific library operations need only their actual schema authority.

Rational's claimed profile requires canonical construction, equality/order, negation and basic add/sub/mul/div according to normalized-result representability. Selected mathematical model/operation identities determine semantic specialization where meaningful; proof, assumptions and admission policy belong to exactly bound compilation authorization. A law plus fresh candidate audits is not automatically a source-to-candidate transformation proof.

Callable protocols, construction capture capabilities, occurrence requirements and candidate meets remain distinct. A closure must satisfy exposed guarantees, and callback acquisition obligations survive zero-invocation/failing traversal paths. Physical retain/free behavior supplies no independent semantic permission.

Runtime/FFI and native artifacts require exact host lifetimes, status, cleanup and nonsemantic-byte externalization. Historical AOT algorithms/tests may be reviewed under current backend-legal authority; neither unchanged restoration nor a mandatory universal byte bundle is required.

No rows authorize SIMD, MAE, SRE, LoomLab, broad new ontology, typed staging, cyclic data, or generic source execution. Their historical evidence and desired modern placement remain preserved pending separate contracts.


## Draft.5 routing and preservation

All 103 recovered capability rows and their historical evidence/status remain. No primitive is deleted or promoted to implementation completion. Rational's named Pure-Loom carrier prerequisites, local/imported Eq/Ord/Monoid routing, generic equality routing and CurrentClosure's enclosing callable authority are clarified.

Local static algebra is required for Public Language and rejects unsupported/missing evidence. Global/imported lookup remains separate. Runtime-selected dictionaries remain a preserved language capability under W4-DYN with semantic interface, complete callable methods, admission, publication, borrowing, promotion/escape, failure cleanup and destruction evidence. They are not created merely by local model declarations, not required for unclaimed Public Language/Foundation, and not a reason to defer ordinary closures or indirect calls. Unsupported executable dynamic requests fail explicitly. This is an intentional proposed release-scope decision, not historical erasure or a new primitive row.

