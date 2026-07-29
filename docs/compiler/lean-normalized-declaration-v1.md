# Lean Normalized Declaration IR v1

Status: **normative import boundary; implementation planned**  
Depends on: [MasterGraph Schema v1.2](mastergraph-schema-v1.md)

The Lean importer preserves a lossless, declaration-oriented record before it
attempts semantic extraction into MasterGraph. This intermediate form is not
Loom source code, is not a physical compiler IR, and is not itself the
authoritative MasterGraph snapshot.

```text
Lean environment/export
    -> LeanNormalizedDeclarationV1
    -> SemanticExtractionRecordV1
    -> validated MasterGraphTransaction
```

## 1. Source artifact identity

```rust
pub enum LeanNameSegmentV1 {
    String(Box<str>),
    Numeric(u64),
}

pub struct LeanQualifiedName {
    pub segments: Box<[LeanNameSegmentV1]>,
}

pub struct LeanSourceArtifactIdentityV1 {
    pub ecosystem: Box<str>,
    pub package_name: Box<str>,
    pub package_version: Box<str>,
    pub module_name: LeanQualifiedName,
    pub source_content_hash: StableSemanticFingerprint,
    pub lean_version: Box<str>,
    pub environment_fingerprint: StableSemanticFingerprint,
}
```

Absolute paths, checkout locations, timestamps, process IDs, and machine names
are execution provenance rather than semantic source identity. A declaration
key combines this structured artifact identity with the qualified declaration
name and normalized declaration fingerprint.

## 2. Declaration record

```rust
pub struct LeanNormalizedDeclarationV1 {
    pub qualified_name: LeanQualifiedName,
    pub source_artifact: LeanSourceArtifactIdentityV1,
    pub declaration_kind: LeanDeclarationKind,
    pub universe_parameters: Box<[LeanUniverseParameterV1]>,
    pub binders: Box<[LeanBinderV1]>,
    pub declared_type: LeanExprV1,
    pub body: Option<LeanExprV1>,
    pub attributes: Box<[LeanAttributeV1]>,
    pub direct_dependencies: Box<[LeanQualifiedName]>,
    pub declaration_group: Option<LeanDeclarationGroupMemberV1>,
    pub transparency: LeanTransparencyV1,
    pub execution_status: LeanExecutionStatusV1,
    pub instance_metadata: Option<LeanInstanceMetadataV1>,
    pub normalized_fingerprint: StableSemanticFingerprint,
}
```

Every ordered field has a canonical ordering contract. Semantically unordered
attributes and dependencies are sorted and deduplicated before hashing.
Binders, universe parameters, applications, and declaration-group members
preserve source-semantic order.

Qualified names and module names retain string and numeric segments exactly.
A rendered dotted name is diagnostic output only and never canonical identity.

## 3. Binders and parameters

```rust
pub enum LeanBinderModeV1 {
    Explicit,
    Implicit,
    StrictImplicit,
    InstanceImplicit,
}

pub enum LeanParameterRoleV1 {
    Ordinary,
    ClassInput,
    OutParam,
    SemiOutParam,
}

pub struct LeanBinderV1 {
    pub ordinal: u32,
    pub name_hint: Option<Box<str>>,
    pub mode: LeanBinderModeV1,
    pub role: LeanParameterRoleV1,
    pub binder_type: LeanExprV1,
}

pub enum LeanInstanceScopeV1 {
    Global,
    Local,
    Scoped(LeanQualifiedName),
}

pub struct LeanInstanceMetadataV1 {
    pub priority: u32,
    pub scope: LeanInstanceScopeV1,
    pub is_default_instance: bool,
    pub parameter_roles: Box<[LeanParameterRoleV1]>,
}
```

Names are diagnostic hints; ordinal scope is authoritative. The importer does
not collapse implicit, strict-implicit, instance, output, or semi-output
parameters into ordinary explicit arguments.

Lean instance priority, default status, scope, and input/output/semi-output
roles are preserved import metadata. They describe Lean elaboration search;
they do not automatically make an imported instance a canonical Loom model.
A separate versioned extraction policy may admit it as named, explicit-only,
canonical, or semantic-only.

## 4. Declaration kind, transparency, and execution

```rust
pub enum LeanDeclarationKind {
    Axiom,
    Theorem,
    Definition,
    Abbreviation,
    Opaque,
    Inductive,
    Constructor,
    Recursor,
    Projection,
    Instance,
    QuotientPrimitive,
}

pub enum LeanTransparencyV1 {
    Reducible,
    Regular,
    Irreducible,
    Opaque,
}

pub enum LeanExecutionStatusV1 {
    Safe,
    Noncomputable,
    Partial,
    Unsafe,
    Meta,
}
```

These classifications remain distinct. A theorem can be opaque and erased; a
definition can be noncomputable; an unsafe or meta declaration can remain
semantically queryable without becoming executable Loom code. Transparency is
part of a named definitional-equality contract, not a global Boolean.

## 5. Normalized expression fidelity

The expression IR preserves at least:

```rust
pub enum LeanExprV1 {
    Sort(LeanUniverseExprV1),
    Const {
        declaration: LeanQualifiedName,
        universe_arguments: Box<[LeanUniverseExprV1]>,
    },
    Local { de_bruijn_index: u32 },
    App {
        function: Box<LeanExprV1>,
        argument: Box<LeanExprV1>,
    },
    Pi {
        binder: LeanBinderV1,
        body: Box<LeanExprV1>,
    },
    Lambda {
        binder: LeanBinderV1,
        body: Box<LeanExprV1>,
    },
    Let {
        binder: LeanBinderV1,
        value: Box<LeanExprV1>,
        body: Box<LeanExprV1>,
    },
    Literal(LeanLiteralV1),
    Projection(LeanProjectionV1),
    Match(LeanMatchV1),
    FixpointReference(LeanDeclarationGroupMemberV1),
    QuotientPrimitive(LeanQuotientPrimitiveV1),
}
```

Universe expressions preserve zero, successor, parameter, `max`, and `imax`
with exact binary association. Persisted records contain no unresolved
metavariables. Normalization may resolve notation and environment references,
but it must not erase declaration kind, binder modes, universe applications,
recursive-group membership, quotient primitives, or direct dependencies.

## 6. Propositions, Booleans, and decidability

Lean `Prop` denotes erased propositions. Loom `Bool` denotes a concrete runtime
value space. They are never silently cast or identified.

An executable branch depending on a proposition requires a decision bridge:

```rust
pub struct DecisionProcedureSchemaV1 {
    pub proposition_family: StableDeclarationKey,
    pub value_space_parameters: Box<[ValueSpaceParameterId]>,
    pub decider: MorphismSchemaId,
    pub true_implies_proposition: EvidenceId,
    pub false_implies_negation: EvidenceId,
}
```

For a relation `R(x, y) : Prop`, the decider is an executable morphism that
produces `Bool` (or an explicitly specified finite decision status), together
with correctness evidence. Static selection may specialize the decider;
dynamic selection may materialize an ordinary model dictionary containing the
decider callable. A proof object is never materialized merely to choose a
runtime branch.

## 7. Quotient boundary

Lean quotient primitives are preserved exactly in the normalized IR:

```text
Quot
Quot.mk
Quot.lift
Quot.ind
Quot.sound
```

Schema v1.2 does not add a `ValueSpaceExpr::Quotient`. Semantic extraction of
a declaration whose meaning depends on quotient construction or elimination
records:

```text
ImportSupport::SemanticOnly {
    reason: QuotientNormalizationDeferred
}
```

and retains its normalized declaration, provenance, and dependency edges. It
must not discard the declaration, pretend the quotient is its representative
space, or mark it executable. Native quotient support requires a later schema
with equivalence evidence, respectful elimination, semantic equality, and an
explicit representation policy.

## 7.1 Inductive normalization boundary

The normalized declaration IR preserves inductive declarations, constructors,
recursors, mutual groups, universe binders, and dependencies. MasterGraph
Schema v1.2 does not yet normalize general recursive or inductive value spaces,
including general executable `Nat`, `List`, and `Option` imports.

Such declarations receive `SemanticOnly { InductiveNormalizationDeferred }`
or a more specific unsupported diagnostic. Existing Loom-native carriers with
independently specified semantics are unaffected; the importer must not infer
their identity from an unimplemented Lean inductive extraction.

## 8. Recursive declaration groups

Mutual definitions and mutual inductives are normalized as one ordered group.
Internal references use member ordinals; external references use qualified
declaration identities. The group fingerprint is computed before member keys,
and a member key is the group key plus its ordinal.

No importer pass may hash mutually recursive declarations independently and
then attempt to repair circular identities afterward.

## 9. Semantic extraction record

Extraction is explicit and field-total:

```rust
pub struct SemanticExtractionRecordV1 {
    pub source_declaration: StableDeclarationKey,
    pub normalized_fingerprint: StableSemanticFingerprint,
    pub field_dispositions: Box<[SemanticFieldDispositionV1]>,
    pub produced_declarations: Box<[StableDeclarationKey]>,
    pub support: ImportSupport,
    pub diagnostics: Box<[SemanticImportDiagnosticV1]>,
}

pub enum SemanticFieldDispositionV1 {
    Represented { field: LeanFieldPath, target: StableDeclarationKey },
    ErasedStatic { field: LeanFieldPath, reason: StaticErasureReason },
    SemanticOnly { field: LeanFieldPath, reason: UnsupportedSemanticReason },
    Unsupported { field: LeanFieldPath, reason: UnsupportedSemanticReason },
}
```

Every semantically relevant normalized field receives exactly one disposition.
Successful extraction therefore cannot silently drop a binder, operation,
relation, law, attribute needed for meaning, quotient primitive, or dependency.
Support is a capability overlay and does not alter the normalized declaration
or its stable semantic content.

## 10. Class extraction pilot

The first controlled fixtures are universe-polymorphic `Semigroup` and
`Monoid` declarations. The expected extraction preserves:

- one universe binder and one theory sort;
- exact operation arities and application conventions;
- closed quantified law propositions;
- extension/inclusion structure and inherited member origins;
- parent-instance metadata and coherent multiple-inheritance paths;
- theorem dependencies, trust metadata, and structured provenance.

The controlled fixtures precede real Mathlib input. A Mathlib `Semigroup`
declaration is the first reality check after the transaction validator and
round-trip serialization are implemented. `Functor` and quotient-heavy
structures remain outside the first pilot.

The real Mathlib `Monoid` reality check occurs only after `Semigroup` and must
verify the actual parent graph rather than a flattened folklore signature.
Every path to a common ancestor must induce coherent mappings.

## 11. Transaction boundary

Parsing and normalization may be incremental, including through a future Salsa
query layer. Their output is only a prepared delta. A non-query
`MasterGraphTransaction` independently validates scopes, references,
universes, declaration groups, theory signatures, evidence, extraction
coverage, and provenance before publishing a new immutable snapshot.

Salsa input, tracked, or interned IDs never cross this boundary as persisted
semantic identity.
