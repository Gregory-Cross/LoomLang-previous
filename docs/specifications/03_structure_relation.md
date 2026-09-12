# Algebraic Theories, Models, and Evidence

## Navigation

**Previous:** [Core Semantics](02_core_semantics.md)
**Up:** [README](README.md)

Loom separates mathematical value spaces, algebraic specifications, model
interpretations, proof evidence, and physical representations. Surface syntax
may provide a unified `struc{}` form, but semantic elaboration classifies these
roles explicitly.

## 1. Semantic vocabulary

### 1.1 `CarrierObject`

A `CarrierObject` is a mathematical value space or sort. It describes what
values mean and how they participate in morphism signatures. It does not define
their byte layout.

The same carrier may admit several representations:

```text
Integer
    ↦ fixed-width I64
    ↦ arbitrary-precision limbs
    ↦ symbolic expression
```

Conversely, two distinct carrier objects may happen to use the same machine
layout. Semantic identity is never inferred from size, alignment, or pointer
shape.

### 1.2 `Representation`

A `Representation` is a target-specific physical realization of a carrier or
callable. It records such properties as:

- physical components;
- size and alignment;
- direct, indirect, or zero-sized passing mode;
- callable entry signature;
- memory layout plans;
- target fingerprint.

Representation is a compiler layer, not part of the mathematical definition of
the carrier.

### 1.3 `AlgebraicTheory`

An `AlgebraicTheory` contains:

```text
sort declarations
operation symbols
relation symbols
quantified laws
```

For example, a monoid theory has a sort `A`, operations
`combine : A × A → A` and `unit : 1 → A`, and associativity and identity laws.

Many-sorted or essentially algebraic theories are sufficient for Loom's
initial foundation. Full dependent types are not required.

### 1.4 `Model`

A `Model` interprets a theory:

```text
theory sort      ↦ concrete carrier object
operation symbol ↦ concrete morphism or primitive
relation symbol  ↦ mathematical relation or executable predicate
required law     ↦ evidence
```

Model identity is explicit. One carrier may have several legitimate models:

```text
AdditiveMonoid<I64>
MultiplicativeMonoid<I64>
```

An unqualified implicit request is accepted only when exactly one eligible
canonical model exists. Named selection and caller-supplied evidence remain
deterministic. Ambiguity and absence are compile-time errors.

### 1.5 `Evidence`

Evidence justifies that a model satisfies a required law. Evidence status is
explicit:

```text
FormallyVerified
CertificateChecked
TrustedBuiltin
TestedOnly
Assumed
```

These statuses express different trust bases rather than one universal numeric
ranking. A compilation-session `EvidencePolicy` decides which statuses it
accepts, and resolution checks every required law independently.

Proof discovery and certificate checking are separate activities. Evidence may
come from the user, a rewriting system, an SMT solver, LoomLab, or an external
proof assistant. Verification cost depends on the certificate system and is
not assumed to be universally linear.

### 1.6 `RuntimeDictionary`

A `RuntimeDictionary` is the physical representation of evidence only when the
required model remains dynamic. It is not the algebraic theory or proof itself.
Static evidence is erased; dynamic evidence uses ordinary represented values,
callable fields, storage plans, ownership, and drop glue.

## 2. Operations, relations, predicates, and laws

### 2.1 Morphisms are first-class arrows

`CatGraph` treats executable morphisms as primitive arrows of its categorical
calculus. In the category of sets, a function may be identified with its graph
as a total functional relation, but Loom does not require every category's
morphisms to be internally encoded as set-theoretic relations.

A functor is an object-and-arrow mapping preserving identity and composition. A
natural transformation is a family of component morphisms satisfying
naturality. Neither is represented merely by setting flags on a generic
relation record.

### 2.2 Mathematical relations versus executable predicates

Distinguish:

```text
MathematicalRelation
    a proposition-valued relation, not necessarily decidable

ComputablePredicate
    executable decision procedure producing Bool

DecidableRelation
    mathematical relation plus evidence that a predicate decides it
```

Writing `A × B → Bool` describes a computable characteristic function. It is
not a universal representation of every mathematical relation.

### 2.3 Laws are quantified propositions

A law retains its quantified context and terms:

```rust
Law {
    context: [a: A, b: A, c: A],
    lhs: combine(combine(a, b), c),
    relation: Equality,
    rhs: combine(a, combine(b, c)),
}
```

A law is not a runtime nullary function `() → Bool`. A test may provide
empirical evidence, and a decidable finite model may check a proposition by
enumeration, but neither changes the law's semantic form.

## 3. Parameterized carriers and functors

A parameterized carrier constructor `F(A)` is not automatically a functor.
Functor structure additionally requires an arrow action:

```text
map : (A → B) → (F(A) → F(B))
```

and evidence for:

```text
map(id) = id
map(g ∘ f) = map(g) ∘ map(f)
```

A constructor may instead be contravariant, bifunctorial, profunctorial,
constrained, relational, or have no lawful mapping action. `Functor<F>` is
therefore a model with evidence, not a syntactic property of generic notation.

Operational compiler fusion requires more than the extensional functor laws
when allocation failure, trap timing, evaluation order, or ownership timing is
observable. Such rewrites require separate implementation-specific operational
evidence.

## 4. Static model resolution

Static resolution selects one exact `ModelId` and operation mapping before
runtime callable materialization.

```text
generic equality use
    + EqualityI64 model
        ↓ specialization
I64Eq primitive
```

Resolved operations are either:

```text
Intrinsic { PrimitiveId, exact signature }
Function  { DefId, exact callable entry signature }
Constant
```

The selected model and evidence identities participate in the specialization
key. Additive and multiplicative monoid specializations therefore remain
semantically distinct even if they share a native ABI.

After the evidence-erasure boundary, static evidence cannot appear in runtime
SSA, captures, ownership dataflow, storage, or ABI classification.

## 5. Runtime dictionary models

A dictionary schema is deterministically derived from its theory and concrete
method/value representations. Physical fields may be alignment-sorted while a
logical mapping preserves every theory operation's identity.

Every callable method remains a contiguous pair:

```text
FunctionRef
EnvironmentRef
```

The schema does not determine ownership. Two sites may share identical bytes
while owning different method environments. Descriptor identity therefore
includes the complete owned-managed-field destruction profile.

### 5.1 Storage

```text
all-static dictionary
    immortal artifact data, no RC

nonescaping runtime dictionary
    fixed stack slot, explicit content destruction

escaping or first-class dictionary
    descriptor-backed RC heap object
```

Construction follows:

```text
allocate or begin raw storage
perform required moves or retains
initialize every method and value field exactly once
publish immutable dictionary
```

Raw dictionaries cannot cross CFG edges. Published payloads are bitwise
immutable; derived evidence constructs a new dictionary rather than mutating an
existing one.

<a id="projection-and-escape"></a>
### 5.2 Projection and escape

Method projection reconstructs the exact callable representation and initially
borrows its environment from the dictionary region. Invocation within that
region is retain-free. Escape requires explicit promotion:

```text
borrowed method environment
    ↓ Retain
owned callable obligation
```

The promoted method may outlive the dictionary. Ownership atoms remain distinct
even when two dictionaries own aliases to the same native environment pointer.

<a id="destruction"></a>
### 5.3 Destruction

Stack dictionary destruction releases every live owned managed field before
ending the slot lifetime. Borrowed and immortal fields are not released. Slot
reuse begins again from raw storage and requires complete reinitialization.

Heap dictionary drop glue is target-native and descriptor-backed. It preloads
and releases only owned managed fields. Function pointers, borrowed fields,
immortal fields, zero-sized values, and padding never appear in the drop plan.

## 6. Equality and other algebraic structures

Operations such as equality, hashing, ordering, duplication, discard, and
monoidal combination are selected through explicit models rather than inferred
from physical representation.

Structural equality may be derived for products, sums, and inductive carriers
when every component has suitable evidence. Callables have no default
extensional equality. Identity equality, floating-point policies, opaque
resources, and cyclic graph equality require explicitly named models.

`Hash<A>` must be coupled to the selected `Equality<A>` by the congruence law:

```text
a = b  ⇒  hash(a) = hash(b)
```

Pointer identity is only a valid optimization fast path for immutable
structural values; unequal pointers do not imply unequal values.

## 7. Proof and optimization boundary

Evidence authorizes a compiler rewrite only for the exact model and accepted
law. Operational side conditions remain explicit:

- effect class;
- totality and status behavior;
- evaluation order;
- allocation behavior;
- ownership behavior;
- callable signature.

The optimizer may emit replayable certificates naming the applied law, model,
evidence, substitution, and checked side conditions. Such certificates explain
and independently validate selected rewrites; they do not make unproved
greedoid or matroid optimality claims.
