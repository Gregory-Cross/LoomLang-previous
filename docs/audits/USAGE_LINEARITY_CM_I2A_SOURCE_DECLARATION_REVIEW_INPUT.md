# UL-CM-I2A Source Declaration Authority Review Input

Status: bounded I2A-C2 declaration/context correction applied;
documentation-only contract resubmitted for narrow adversarial review. No Rust
implementation is authorized by this package.

## 1. Authority and scope

| Role | Commit |
|---|---|
| Frozen UL-CM handoff contract | `65a1560f34b93106ca56a8e4fb27f1a08e13da55` |
| Private I1 substrate | `12465c1a51800c276375ff7083368cc17ba182b3` |
| I1 recursive-current verification | `28434fa8a40daa13cf2057df4e181e3a9749c7b8` |
| I1 final freeze record | `566a4a5cf2a407e02f6745c168b1fd6ff10c8477` |
| Original I2A contract package | `f847a289bedaef546ee1d0845e760d5c33156b18` |
| I2A-C1 binding-scope correction | `9463d666261648a6823659573a0f528da1558873` |

Review target:

```text
docs/compiler/USAGE_LINEARITY_CM_I2A_SOURCE_DECLARATION_CONTRACT.md
```

This checkpoint may only freeze the source/user stable declaration authority
required before general UL-CM-I2. It does not authorize source changes, V5
production publication, EffectAudit migration, UsageLinearity, or backend work.

Production remains:

```text
EffectAuditedCompilation
    -> UsageLinearityAuditUnavailable
```

## 2. Census conclusion

The current compiler has no production-safe input for I1's private
`StableBoundDeclarationAuthorityV1`.

That result is not inferred from missing type names. It follows from the exact
dataflow:

```text
entry file path
    -> Parser / SurfaceGraph
    -> graph merge
    -> BindingResolver / BoundGraph
    -> categorical elaboration / CatGraph
    -> Monomorphizer / MonoCatModule
    -> semantic_signature::derive
```

Every current candidate is incomplete or forbidden:

| Candidate | Current evidence | Classification |
|---|---|---|
| physical entry/module path | `linker.rs` canonicalizes paths; `module_resolver.rs` searches physical roots | Physical lookup only. |
| source span/file | `SourceAnchor::Exact(Span)` and `Span::file` | Diagnostic provenance only. |
| `SurfaceNode::Module` | variant exists; production parser emits independent roots instead | Unimplemented as unit authority. |
| import path segments | retained on `SurfaceNode::Import`, then import nodes are omitted by merge | Partial semantic edge, not global unit identity. |
| surface/bound/categorical roots | arena IDs plus ordered root vectors | Snapshot-local topology. |
| `BoundNode::Lambda::name` | exact bound spelling survives | Valid declaration-coordinate component only after stable unit/binding-scope authority exists. |
| `BoundId` and binding environment | exact within a bound snapshot; environment is transient | Snapshot-local, insufficient. |
| `CatGraph::names` / `parameter_counts` | populated by elaboration for named roots | Partial interface authority, no unit/binding-scope identity. |
| `MonoCatDefinition::name` | copied or synthesized from arena IDs | Diagnostic; never sole authority. |
| `DefinitionKind` / `user_parameter_count` | retained on `MonoCatDefinition` | Executable/interface content, not declaration root. |
| semantic/concrete signatures | derived after monomorphization | Semantic content, not declaration provenance. |
| I1 fixture ordinal | private `#[cfg(test)]`-reachable proof substrate | Test-only; cannot become production authority. |

## 3. Exact source evidence

### Parser and surface ownership

- `src/parser/parser.rs` marks parsed top-level elements as roots but does not
  create a stable unit record.
- `src/pcg/arena.rs` stores only surface nodes, provenance, and roots.
- `src/pcg/surface_node.rs` contains `Module` and `Import` variants; only the
  latter participates in the current parser/linker production flow.
- `src/pcg/types.rs` stores physical file, line, column, and offset in `Span`.

### Link and merge

- `src/compiler/linker.rs::link_unclassified` accepts only `entry_file` and
  canonicalizes it as a path.
- `compile_module` uses physical paths for the cache/cycle set and parses with
  that path as diagnostic provenance.
- `ModuleResolver::resolve_relative_to` may choose the importing directory or a
  configured search path.
- `plan_merge` omits import nodes and `apply_merge` copies only nodes,
  provenance, and roots. No declaring-unit table survives.

### Binding

- `BindingResolver::resolve` predeclares top-level functions by exact name and
  maps names to raw `BoundId` values.
- `BoundNode::Binder(String)` explicitly describes the string as
  debugging/printing data.
- `BoundGraph` has no compilation-unit, binding-scope, or stable declaration
  table.
- named duplicate declarations in one merged namespace are not a V5-safe
  disambiguated authority; root order/last binding cannot be used.

### Elaboration and monomorphization

- `categorical_elaboration::elaborate` transfers root name and parameter count,
  plus exact static-target and capture-source relations.
- `CatGraph` has no stable source origin table.
- `Monomorphizer::monomorphize` allocates `DefId` in root iteration order.
- unnamed roots and generated helpers receive names containing raw `CatId`.
- `MonoCatDefinition` retains name, kind, user parameter count, root,
  signature, and `SourceAnchor`, but no source or specialization lineage.

### Semantic signature and I1

- `semantic_signature::derive` creates type and callable semantic content; it
  does not create declaration provenance.
- I1's private `SourceOwnerAuthoritySetV1::fixture` mints sealed bound bytes
  from fixture ordinals. The module has no production caller and its ordinal is
  intentionally non-authoritative.

## 4. Frozen I2A decision

The contract does not bless any current inadequate field. It adds one explicit
upstream semantic input and preserves its consequences:

```text
SourceCompilationIdentityContextV1
    namespace identity
    entry logical-unit coordinate
    exact import-edge-to-logical-unit mapping

StableSourceCompilationUnitIdentityV1
    namespace + logical unit coordinate

StableBindingScopeIdentityV1
    one linked unqualified scope for the current compilation

StableSourceDeclarationIdentityV1
    source unit + source declaration kind + exact bound name

StableBoundDeclarationAuthorityV1
    source declaration + exact bound parameter/binding-scope relation

StableExecutableDefinitionIdentityV1
    source declaration + semantic specialization

StableCallableOwnerDefinitionIdentityV5
    executable definition + bound/application/executable-kind authority
```

The source identity context is a sealed semantic manifest, not a path map. The
physical resolver locates bytes separately and must be checked against the
logical import mapping.

The manifest is immutable semantic source-entry authority supplied before
parsing/linking. No downstream pass may create or replace it to repair missing
declaration identity.

## 5. Deliberate semantic decisions

### 5.1 Declaration identity is not content identity

Editing a function body or inferred signature does not automatically create a
new source declaration identity. The declaration remains the same coordinate;
separate semantic/content identities record its changed meaning.

Equal bodies and signatures do not merge declarations.

### 5.2 Exact names under current binding semantics

The current binder compares exact Rust `String` values. I2A therefore uses
length-framed exact UTF-8 name bytes and does not silently impose Unicode
normalization. A function rename changes declaration identity. Parameter
alpha-renaming does not, because parameter authority uses owner-relative role
and ordinal rather than display name.

### 5.3 Source origin and binding scope are separate

The source unit identifies where a declaration originated. Current binding does
not give each unit a namespace: imported roots are merged, then predeclared by
exact name in one environment.

I2A-C1 established:

```text
LinkedCompilationScope(namespace, entry unit)
```

for every root in the current linked compilation. The import mapping cannot
create an implicit child scope. Future lexical/module scopes require a new
reviewed producer and variant/schema.

Source declaration identity includes source unit, source declaration kind, and
exact bound name. It deliberately excludes the linked binding scope, so the
same declaration remains stable when its unit is compiled standalone or
imported by another entry program.

Binding-session authority remains separate. Binding admissibility uses:

```text
linked-compilation binding scope + exact bound name
```

`DefinitionKind` and source unit do not disambiguate that current binder key.
The exact linked scope is retained in `StableBoundDeclarationAuthorityV1`, not
in `StableSourceDeclarationIdentityV1`.

Thus the same `UnitB::f` in namespace `N` has one source declaration identity
whether `UnitB` is the entry unit or `UnitA` imports it. The two transactions
have different linked binding scopes and may have different bound/context
authority. Entry-unit identity never feeds declaration reconstruction.

### 5.4 No declaration ordinal

Named source declarations are coordinated by stable unit, declaration kind,
and exact bound name. Unrelated declarations may be inserted or reordered
without changing existing identities. The separate binding key remains linked
scope plus exact name.

Same name in one linked binding scope rejects as a duplicate, even when the
declarations originate in different source units or have different later
`DefinitionKind` values. It is not distinguished by source position, body
digest, or declaration-list ordinal.

### 5.5 Anonymous roots fail closed

The current `_` top-level form has no stable semantic declaration coordinate
once paths, spans, content digests, and ordinals are excluded. V1 does not
invent one. Such a root cannot publish V5 authority until an explicit source
declaration key or stronger reviewed coordinate exists.

### 5.6 Unit identity is explicit

The current language lacks an authoritative module declaration. The contract
therefore requires host-supplied namespace/unit authority rather than
pretending `SurfaceNode::Module`, a file path, or a whole-file digest is
normative.

Logical unit rename changes unit and declaration identities. Filesystem
relocation does not. A unit identity is an origin container, not an implicit
module binding scope.

### 5.7 Specialization is a separate lineage layer

The current nongeneric path receives an explicit no-substitution identity.
Future generic instantiations bind stable semantic substitutions without target
or representation data. One source declaration can therefore own multiple
executable definitions without identity collapse.

## 6. Canonical and reconstruction firewall

Frozen domains:

```text
LOOM\0SOURCE_COMPILATION_IDENTITY_CONTEXT\0V1
LOOM\0SOURCE_NAMESPACE\0V1
LOOM\0SOURCE_COMPILATION_UNIT\0V1
LOOM\0BINDING_SCOPE\0V1
LOOM\0SOURCE_DECLARATION\0V1
LOOM\0BOUND_DECLARATION_AUTHORITY\0V1
LOOM\0SEMANTIC_SPECIALIZATION\0V1
LOOM\0EXECUTABLE_DEFINITION\0V1
LOOM\0CALLABLE_OWNER_DEFINITION\0V5
```

All identities retain complete canonical bytes. Digests are collision-checked
indexes only. Independent validation reconstructs from predecessor
unit/root/bound/origin tables and rejects missing, ambiguous, duplicate, or
tampered authority.

The following never enter identity bytes:

```text
path, URI, current directory, search path
whole-file bytes/digest
SourceAnchor/span/offset/line/column
raw graph/definition IDs
insertion or query order
display name alone
V2/V4 authority
target or physical compiler facts
```

## 7. Expected future implementation boundary

The contract identifies the minimum preservation path but intentionally does
not choose exact Rust field placement:

```text
source identity context
    -> source-unit/root table before merge
    -> one linked binding scope + binding-issued source/binder authority
    -> CatGraph root origin
    -> MonoCatDefinition source/specialization/generated origin
    -> private V5 owner producer
```

The implementation checkpoint must remain identity-only. General I2 candidate
requirements, topology publication, and EffectAudit migration remain separate
review gates.

## 8. Adversarial review questions

Reviewers should challenge these exact decisions:

1. Is an explicit namespace/unit/import identity manifest the smallest honest
   authority given the current absence of a module declaration?
2. Is any current committed source field a stronger stable unit or binding-scope
   authority than the census identifies?
3. Does the contract correctly model current V1 as one linked unqualified
   binding scope, without laundering distinct source units into module scopes?
4. Does the same logical `UnitB::f` retain one source declaration identity when
   compiled standalone and when imported under another entry unit, while its
   bound/context authority records the different linked scope?
5. Should exact bound function name remain part of V1 declaration identity, or
   is there a stronger already-implemented semantic coordinate? If proposed,
   identify its current producer.
6. Is rejecting same-name declarations in one linked scope preferable to
   introducing an unstable source ordinal?
7. Is fail-closed treatment of anonymous top-level `_` declarations complete,
   or does committed source contain a stable coordinate the contract missed?
8. Does the no-substitution specialization tag preserve a clean future generic
   boundary without fabricating generic support today?
9. Can the unit/binding-scope/root/bound/origin tables be preserved atomically
   through the current merge and transform APIs without making diagnostic
   provenance authoritative?
10. Does any identity dependency accidentally flow backward from semantic
   content, V4 topology, EffectAudit, UsageLinearity, target, or backend data?

Any proposed alternative must satisfy relocation, arena renumbering,
declaration reordering, equal-content distinctness, exact binding-scope
resolution, and complete-byte collision closure simultaneously.

## 9. Required later crucibles

The contract requires twenty-three implementation crucibles covering:

- arena/`DefId` renumbering;
- filesystem and diagnostic-span perturbation;
- equal content in distinct declarations;
- same names in source units compiled independently;
- the same unit/declaration compiled standalone and imported retaining identical
  source identity while linked scope and bound/context authority differ;
- same names from different units colliding in one linked binding scope;
- no claimed lexical/module scope before a real producer exists;
- import-unit mapping unable to mint an implicit binding scope;
- no post-binding name substitution;
- unrelated allocation/insertion/reordering independence;
- one source declaration with multiple semantic specializations;
- explicit nongeneric specialization;
- generated-helper V5 lineage;
- contextual protocol declarations over shared local interning;
- wrong-local-protocol rejection;
- path/span/file-digest rejection;
- missing namespace/unit/import/binding-scope/root failure;
- anonymous-root failure;
- full-byte collision closure;
- reverse-order independent reconstruction;
- exact resource limits and 512 KiB lifecycle cleanup.

No test is added by this documentation-only checkpoint.

## 10. Validation and changed-path gate

This package must change exactly:

```text
docs/compiler/USAGE_LINEARITY_CM_I2A_SOURCE_DECLARATION_CONTRACT.md
docs/audits/USAGE_LINEARITY_CM_I2A_SOURCE_DECLARATION_REVIEW_INPUT.md
```

Required documentation validation:

```text
cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check
cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest
git diff --check
```

No Rust test matrix is necessary because the checkpoint changes no Rust or
executable requirement manifest.

## 11. Stop condition

Submit these two documents for adversarial review and stop.

Not authorized:

```text
I2A Rust
general UL-CM-I2
V5 production topology
EffectAudit migration / I3
UsageLinearity
target/backend work
```
