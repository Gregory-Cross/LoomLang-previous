# UL-CM-I2A: Source/User Stable Declaration Authority

Status: documentation-only contract checkpoint with the bounded I2A-C2
declaration/context correction applied. UL-CM-I1 is frozen. General UL-CM-I2,
V5 production publication, EffectAudit migration, UsageLinearity, and every
target/backend phase remain unauthorized.

Frozen authority:

```text
65a1560f34b93106ca56a8e4fb27f1a08e13da55
Freeze the UsageLinearity CM handoff contract

12465c1a51800c276375ff7083368cc17ba182b3
Add private callable usage authority substrate

28434fa8a40daa13cf2057df4e181e3a9749c7b8
Prove complete recursive-current origin authority

566a4a5cf2a407e02f6745c168b1fd6ff10c8477
Freeze the UsageLinearity CM I1 verification

f847a289bedaef546ee1d0845e760d5c33156b18
Specify stable source declaration authority

9463d666261648a6823659573a0f528da1558873
Separate source origin from binding scope
```

This contract answers one question:

> What already-bound semantic authority uniquely identifies a source/user
> declaration across the transformations leading to `MonoCatModule`, and what
> upstream record is required when that authority is currently lost?

It does not merely specify a stable hash.

## 1. Boundary and outcome

The exact current-source census proves that the compiler cannot construct a
V5-safe source/user owner identity from its retained production data.

Current production retains pieces of declaration information, but no complete
stable declaration or binding-context root:

```text
name                         without a stable unit
raw BoundId/CatId/DefId      snapshot-local
SourceAnchor                 diagnostic and path/span-sensitive
user_parameter_count         interface content, not declaration provenance
semantic signature           semantic content, not declaration provenance
linked binding environment   transient and not preserved as stable authority
```

Therefore I2A freezes the smallest required upstream addition:

```text
SourceCompilationIdentityContextV1
    -> StableSourceCompilationUnitIdentityV1
        -> StableSourceDeclarationIdentityV1
            + StableSemanticSpecializationIdentityV1
                -> StableExecutableDefinitionIdentityV1

SourceCompilationIdentityContextV1
    -> StableBindingScopeIdentityV1

StableSourceDeclarationIdentityV1
    + StableBindingScopeIdentityV1
        -> StableBoundDeclarationAuthorityV1

StableExecutableDefinitionIdentityV1
    + StableBoundDeclarationAuthorityV1
        -> StableCallableOwnerDefinitionIdentityV5
```

The context is explicit compilation input. It is not inferred from a source
file path, current directory, search path, source span, whole-file digest, or
arena allocation.

`SourceCompilationIdentityContextV1` is semantic source-entry authority
supplied before parsing or linking and immutable for the complete compilation
transaction. No downstream phase may create, replace, or repair it.

Production remains:

```text
EffectAuditedCompilation
    -> UsageLinearityAuditUnavailable
```

## 2. Exact current-source census

### 2.1 Parser and surface graph

The parser creates one `SurfaceGraph` containing nodes, roots, and
`SourceAnchor` provenance. It does not create a stable source compilation-unit
record. `Parser::new_with_file` copies the physical path into diagnostic spans.

`SurfaceNode::Module` exists as an arena variant, but the production parser does
not wrap parsed files in it. It is not current compilation-unit authority.

`SurfaceNode::Import { module_path }` preserves source import segments. Those
segments are meaningful import-edge syntax, but are not by themselves a global
unit identity: the entry unit has no such import edge, and the resolver may
interpret the same segments relative to an importing directory or a configured
search path.

Classification:

| Current field | Classification | I2A disposition |
|---|---|---|
| `SurfaceGraph::nodes`, `roots` | snapshot-local topology | Never stable identity. |
| `SurfaceNode::Module::name` | unused production surface | Cannot be treated as implemented authority. |
| `SurfaceNode::Import::module_path` | semantic import-edge spelling, incomplete unit authority | Preserve as an edge coordinate; resolve through the explicit identity context. |
| `SourceAnchor::Exact(Span)` | diagnostic provenance | Excluded from identity bytes. |
| parser file path | physical/diagnostic | Excluded from identity bytes. |

### 2.2 Linker and module resolver

`Linker::link_unclassified` begins from a canonicalized filesystem path.
`compile_module` caches and detects cycles by `PathBuf`, parses each file, then
merges imported graphs into one `SurfaceGraph`. `ModuleResolver` selects a file
relative to the importing directory or from physical search paths.

The merge preserves nodes, roots, and provenance, but does not retain the
source unit that owned each root. Import nodes are deliberately omitted.
Consequently the unified graph cannot distinguish two equal declaration names
owned by distinct logical source units without consulting excluded file paths.

Classification:

| Current field | Classification | I2A disposition |
|---|---|---|
| entry `PathBuf` | physical lookup | Never identity. |
| module cache/stack paths | physical session state | Never identity. |
| resolver search path/order | physical policy | Never identity. |
| import segments | partial semantic edge | Bind to an explicit logical-unit mapping before merge. |
| merged-root order | allocation/publication order | Never identity. |

### 2.3 Binding and `BoundGraph`

Binding predeclares named top-level functions and resolves every bound variable
to an exact `BoundId`. The transient environment maps exact strings to bound
IDs. `BoundNode::Binder(String)` documents that the stored binder name is for
debugging/printing. `BoundNode::Lambda` retains an optional function name,
parameter IDs, body, captures, and analysis flags.

This is exact within one bound snapshot but insufficient across snapshots:

- the declaring unit and stable binding scope are absent;
- `BoundId` depends on arena allocation;
- the transient lexical environment and parent-scope relation are discarded;
- duplicate names in the merged binding scope do not receive a stable rejection
  authority suitable for V5;
- diagnostic spans still carry physical paths and offsets.

The exact bound string comparison is nevertheless relevant. For V1, source
declaration names use their exact UTF-8 bytes as binding compares them today.
No Unicode normalization is silently introduced. A future normalization rule
requires a new schema version.

### 2.4 Categorical elaboration

Elaboration transfers only these root-level declaration fragments:

```text
CatGraph::names[root]
CatGraph::parameter_counts[root]
CatGraph::provenance[root]
```

It preserves exact resolved static targets as root relations and preserves
owner-relative capture-source ordinals. Those are valuable bound relations,
but it drops compilation-unit identity, binding-scope identity, and a stable
source declaration origin.

`CatGraph` is pre-monomorphic, structural, point-free, and target-independent.
That does not make its arena IDs declaration identity.

### 2.5 Monomorphization and `MonoCatDefinition`

Monomorphization allocates `DefId` values in `CatGraph::roots` order. A root
definition receives:

```text
name
DefinitionKind
user_parameter_count
MonoCatId root
optional concrete signature
SourceAnchor provenance
```

If a name is absent, the current fallback embeds `CatId` in `fn_<id>`.
Generated Curry/Fix/Uncurry helper names also embed arena IDs. These strings are
diagnostic and categorically forbidden as stable declaration authority.

The temporary `CatId -> DefId` root mapping is discarded. No stable source
origin or specialization relation is stored on `MonoCatDefinition`.

### 2.6 Semantic signature derivation

`semantic_signature::derive` establishes concrete and semantic type content,
callable protocol content, and exact reachable-node signature coverage. It does
not establish source declaration provenance.

Equal semantic signatures may belong to distinct declarations. The callable
signature interner may intentionally assign one local
`CallableEntrySignatureId` to multiple declaration relations. Neither semantic
signature bytes nor local interning can replace declaration authority.

### 2.7 I1 fixture boundary

UL-CM-I1's private `SourceOwnerAuthoritySetV1::fixture` mints
`StableBoundDeclarationAuthorityV1` from fixture-supplied ordinals. It is sealed
and sufficient for the private I1 proof, but it has no production caller and is
not a source declaration producer.

The I1 fixture ordinal must not be promoted, generalized, or populated from
`DefId`/root order in I2A.

## 3. Required identity layers

The following layers are distinct and may not be aliases merely because their
current V1 bytes happen to share inputs.

### 3.1 `StableSourceNamespaceIdentityV1`

A declaration identity begins in an explicitly supplied semantic namespace.
Until the language has a normative package/module declaration, the compilation
host must provide this namespace through a sealed source-identity manifest.

The namespace is declaration authority, not a file location. Its canonical
form is an ordered, nonempty sequence of exact UTF-8 segments. Empty segments,
`.`/`..`, platform separators, drive letters, and path normalization reject.

### 3.2 `StableSourceCompilationUnitIdentityV1`

A compilation unit identity consists of:

```text
StableSourceNamespaceIdentityV1
+ canonical logical unit coordinate
```

The logical unit coordinate is an ordered, nonempty sequence of exact UTF-8
segments declared by the source-identity context. It is not derived from the
resolved file path.

The current source language has no authoritative module declaration. I2A must
not pretend otherwise. The future implementation must add a
`SourceCompilationIdentityContextV1` to the source compilation boundary:

```text
namespace identity
entry logical-unit coordinate
exact import-edge mapping:
    (importing logical unit, import segments)
        -> imported logical unit
```

The physical `ModuleResolver` remains responsible only for locating bytes. It
must return or be checked against the separately supplied logical mapping.

Within one compilation session:

- one logical unit identity resolves to exactly one parsed source unit;
- one parsed source unit cannot claim two logical unit identities in V1;
- a missing or ambiguous import-edge mapping rejects;
- physical relocation or search-path changes do not change stable bytes;
- raw whole-file bytes are never the compilation-unit identity.

Single-file compilation still requires an explicit namespace and entry-unit
coordinate before V5 production publication. Existing path-only entry APIs may
continue serving the frozen V4 path, but cannot mint I2A authority.

### 3.3 `StableBindingScopeIdentityV1`

A source compilation unit identifies where a declaration originated. It is not
automatically the scope in which that declaration competes for an unqualified
name.

Current production merges imported roots into one `SurfaceGraph` before
binding. `BindingResolver` then predeclares every named root in one exact
string-to-`BoundId` environment. I2A V1 therefore has exactly one implemented
binding-scope variant:

```text
LinkedCompilationScope {
    namespace: StableSourceNamespaceIdentityV1,
    entry_unit: StableSourceCompilationUnitIdentityV1,
}
```

Every root participating in that linked compilation uses the same binding
scope, regardless of its source unit. Import-unit mappings cannot mint an
implicit child binding scope.

The complete import mapping remains immutable transaction authority, but does
not enter the linked-scope bytes: adding an unrelated import must not rename the
existing binding scope. The stable namespace and entry unit identify the
current linked compilation's unqualified scope.

Future genuine module-qualified or lexical declaration scopes require a new
reviewed variant/schema when their binder producer exists. I2A V1 must not
claim those production semantics merely because source units are distinct.

### 3.4 `StableSourceDeclarationIdentityV1`

For the current named root function grammar:

```text
StableSourceCompilationUnitIdentityV1
+ source declaration kind
+ exact bound declaration name bytes
```

The exact bound function name is semantic declaration spelling in the current
language and therefore participates in declaration identity. Renaming a source
function changes its declaration identity.

Two independently declared functions with equal bodies and signatures retain
distinct declaration origins whenever their unit, kind, or exact bound name
differs.

Declaration identity and binding admissibility are separate predicates:

```text
declaration identity:
    source unit + declaration kind + exact bound name

binding-session authority:
    linked-compilation binding scope

current V1 binding key:
    linked-compilation binding scope + exact bound name
```

Consequently `UnitA::f` and `UnitB::f` have distinct source origins, but if both
units participate in one current linked compilation they collide in the same
unqualified binding scope and must reject before authority publication.

Conversely, `UnitB::f` has the same source declaration identity when `UnitB` is
compiled as the entry unit and when another entry unit imports `UnitB`. The two
transactions have different linked binding-scope identities and therefore may
have different bound/context authority, but the entry unit is never an input to
`UnitB::f`'s source declaration identity.

`DefinitionKind` does not disambiguate the current binding key because the
binder maps names directly to `BoundId`. Same-name declarations are not
disambiguated by kind, unit, ordinal, span, body digest, or “first match.”

Anonymous top-level `_` functions lack a stable declaration coordinate in the
current language. They cannot mint V5 source declaration authority. They fail
closed until a separately reviewed explicit source declaration key or stronger
semantic coordinate exists.

Unrelated declaration insertion or reordering does not change the stable bytes
of an existing named declaration. Declaration-list ordinal is excluded.

### 3.5 `StableBoundDeclarationAuthorityV1`

The production replacement for the I1 fixture is a sealed bound record, not a
caller-authored byte string:

```text
source declaration identity
exact bound declaration kind
exact logical parameter boundary
ordered owner-relative parameter binder coordinates
exact binding-scope relation
```

Parameter binder coordinates are dense owner-relative semantic ordinals with
explicit binder-role tags. Raw `BoundId` and parameter display names are not in
canonical bytes. Parameter alpha-renaming therefore does not change bound
declaration authority; changing parameter count/order or declaration boundary
does.

The record is produced once during binding and preserved through later graphs.
No later phase may rebuild it from `MonoCatDefinition::name`.

The binding scope is contextual authority for this bound compilation, not an
input to `StableSourceDeclarationIdentityV1`. The same source declaration may
therefore retain one source identity while receiving different bound authority
when compiled under different entry-unit scopes.

### 3.5.1 Selected C2 generated-form source census (October 1 implementation)

The selected C2 completeness repair retains a sibling `GeneratedFormCensusV1`
beside bound authority. It does not extend the bound identity payload above or
the executable identity below. Its domain is
`LOOM\0SOURCE_GENERATED_FORM_CENSUS\0V1`; the payload contains a schema byte `1`,
the complete length-framed bound-authority bytes, a checked `u32` Let count,
a checked `u32` nested-lambda count, and their ordered `u16` parameter counts.
All-zero censuses are present. A zero-parameter nested lambda contributes one
census element and no curried helper layer.

Binding enumerates the completed declaration body in structural preorder,
excluding the declaration's own Lambda and not following binder, capture or
reference edges. Let and nested-lambda coordinates are root-relative ordinals.
Elaboration and monomorphization carry the exact construction/helper association;
curried layer zero is outermost, while an Iterate realization carries its actual
parameter boundary in one layer. Arena coordinates remain diagnostic associations.

The transport checker independently validates every populated origin's seal
before its empty return, reconciles the complete census with retained rows, then
requires each source-scope Closure to have one checked declared-stage, Let or
nested-lambda classification. The classification is temporary; it supplies no
C8 capability permission. Required-root membership remains independently checked.

Only the exact-source witness binds this sibling and its complete associations.
It is excluded from callable-owner, occurrence, protocol, graph, SCC and behavior
identity inputs. A coherently relabelled source census can remain internally
consistent; its exact-source bytes must differ without acquiring independent
source provenance. Implementation and targeted review evidence are tracked under
`C:\Users\grego\.codex\reviews\2026-10-01-C2-IMPLEMENTATION`.
This selected implementation contract is not a completed review or cutover claim.

### 3.6 `StableSemanticSpecializationIdentityV1`

Source declaration identity and executable specialization identity remain
separate.

The specialization identity contains the exact ordered semantic substitution
for declared generic/value-space parameters, using stable target-independent
semantic-object identities. It excludes target layout, ABI, representation,
ownership, RC, and backend facts.

The current nongeneric bootstrap path uses an explicit
`MonomorphicNoSubstitutionV1` variant. It does not treat an inferred signature
or an ambiguous empty byte string as a specialization key.

When generic monomorphization is implemented, one source declaration with two
different semantic substitutions produces two distinct executable identities
while retaining one source declaration identity.

### 3.7 `StableExecutableDefinitionIdentityV1`

An executable definition identity is:

```text
StableSourceDeclarationIdentityV1
+ StableSemanticSpecializationIdentityV1
```

It is declaration lineage, not body content. Equal executable content does not
merge separately declared source definitions.

### 3.8 `StableCallableOwnerDefinitionIdentityV5`

For a source/user callable owner, derive the V5 owner from:

```text
StableExecutableDefinitionIdentityV1
+ StableBoundDeclarationAuthorityV1
+ exact executable DefinitionKind
+ exact source application declaration boundary
```

This preserves I1's requirement that executable kind and logical parameter
boundary are explicit while replacing fixture bytes with real bound authority.

For generated Curry/Fix/Uncurry helpers, retain the frozen I1 rule:

```text
exact V5-safe owner identity
+ owner-relative structural construction occurrence
+ construction kind
+ generated-rule identity
```

Generated helpers do not pretend to be source declarations. Their provisional
origin relation must survive monomorphization without embedding raw `CatId` or
`DefId`; final identity remains derived in the V5 callable session.

### 3.9 Protocol declaration and semantic content

Keep distinct:

```text
StableCallableOwnerDefinitionIdentityV5      declaration lineage
StableCallableProtocolDeclarationIdentity    declaration relation
CallableSemanticProtocolIdentity             semantic content
CallableEntrySignatureId                     snapshot-local interning coordinate
TopologyBoundCallableProtocolRefV5            exact contextual relation
```

One local `CallableEntrySignatureId` may participate in multiple stable
declaration relations. A global local-signature-to-one-declaration map remains
forbidden.

## 4. Required upstream preservation path

The future implementation must add stable authority at the earliest correct
boundary and preserve it monotonically:

```text
source identity manifest
    -> parsed source unit/root authority
    -> linked binding-scope + bound declaration authority
    -> categorical root origin
    -> monomorphized source/executable origin
    -> V5 callable owner derivation
```

Equivalent side tables are acceptable, but the authority must remain immutable
and exact.

At minimum the implementation needs:

1. a source compilation identity context on the linker/source entry boundary;
2. a stable logical unit identity attached before graph merge;
3. a root declaration origin table copied atomically by surface transforms and
   merge;
4. one explicit linked-compilation binding scope plus a binding-issued stable
   declaration/binder authority table;
5. a `CatGraph` root-origin table populated by categorical elaboration;
6. a `MonoCatDefinition` origin that distinguishes source, specialization, and
   generated-helper lineage.

The exact Rust placement is deferred to implementation review. These records
must not be exposed through unchecked/raw/test-only proof constructors.

## 5. Binding and merge rules

### 5.1 No post-binding name resolution

Forbidden after binding:

```text
linear search by definition name
first matching string
re-resolution through display names
scope reconstruction from provenance
root-order or DefId inference
```

Static references retain their exact already-bound declaration identity just as
they currently retain an exact root relation.

For current V1 roots, binding admissibility is checked before publication using
the exact key:

```text
StableBindingScopeIdentityV1
+ exact bound name bytes
```

Source unit and declaration kind do not create another unqualified namespace.

### 5.2 Atomic source-graph merge

`plan_merge` must eventually validate and copy source identity authority along
with nodes, roots, and provenance. Publication is atomic. A copied declaration
without its unit/binding-scope authority, or an authority entry without its
root, is invalid.

Physical provenance remains verbatim for diagnostics but is not compared for
semantic identity.

### 5.3 Duplicate and alias rejection

Reject structurally:

- duplicate exact name in one linked-compilation binding scope, including when
  the declarations originate in different source units;
- one logical unit identity bound to multiple parsed units;
- one parsed unit bound to multiple logical identities in V1;
- import edge without an identity-manifest mapping;
- import-unit mapping offered as an implicit binding-scope boundary;
- stable digest equality with unequal canonical bytes;
- raw path/span/name-only authority offered as a replacement.

## 6. Canonical grammar

The frozen domains are:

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

Every canonical encoding uses:

- explicit domain and version bytes;
- manual variant tags;
- fixed-width little-endian integers;
- length-framed byte strings and lists;
- exact UTF-8 source-name bytes under current binding semantics;
- dense owner-relative ordinals only where the owner and role are explicit;
- canonical stable ordering for sets/maps;
- checked length and aggregate arithmetic;
- retained complete canonical bytes.

A digest/fingerprint is only a collision-checked index. Equal digest plus
unequal complete bytes rejects. No `serde` or debug representation defines
authority.

## 7. Forbidden identity inputs

No stable source/user declaration layer may depend on:

```text
filesystem path or URI
absolute/relative source path
current directory or search path
file bytes or whole-file digest
byte offset, line, column, or SourceAnchor
raw SurfaceId, BoundId, CatId, MonoCatId, or DefId
arena/root/declaration insertion order
signature-table or HashMap iteration order
pointer/address
display/debug name alone
V2 CanonicalDefinitionIdentity
V4 protocol/topology bytes
target, ABI, representation, layout, RC, LIR, or backend data
```

Source declaration spelling participates only in the exact bound semantic
coordinate specified above.

## 8. Independent reconstruction

Validation reconstructs authority from predecessor records, never from stored
V5 output.

Independent reconstruction must use a separate traversal/worklist and must
prove:

```text
manifest unit mapping is total and unambiguous
linked-compilation binding scope is unique and immutable
each source root has exactly one declaration coordinate
each bound root preserves the same source declaration identity and binds the
    exact current linked-compilation scope
source declaration reconstruction never consults the linked entry-unit scope
each categorical root preserves the bound origin
each MonoCat source definition preserves source + specialization lineage
generated helpers have one complete acyclic owner-relative origin set
local protocol content matches contextual declaration relation
stored canonical bytes equal reconstructed bytes
```

Reject:

```text
wrong unit or binding scope
fabricated binding scope
wrong declaration kind/name coordinate
wrong source declaration
wrong specialization
missing/ambiguous/duplicate origin
generated helper attached to the wrong owner
stored bytes differing from reconstruction
equal digest with unequal bytes
```

## 9. Resource and lifecycle requirements

The future implementation must add bounded counters for source units,
declarations, binding-scope records, lexical depth, import edges, parameter
binder records, specialization entries, canonical bytes, identity work, and
aggregate work.

All arithmetic is checked. Construction and reconstruction are bounded-stack.
Late failure publishes no partial authority and releases all temporary
canonical bytes/tables. The 512 KiB stack crucible remains required.

I2A contract work itself adds no Rust and therefore executes no new resource
tests.

## 10. Required implementation crucibles

The later I2A implementation review must include at least:

1. same source declaration under raw arena/`DefId` renumbering -> identical
   stable bytes;
2. filesystem relocation -> identical unit/declaration bytes;
3. `SourceAnchor` file/offset/line perturbation -> identical bytes;
4. equal bodies and semantic signatures in independent declarations retain
   distinct source declaration identities;
5. same name in two source units compiled independently -> distinct declaration
   identities;
6. in namespace `N`, the same `UnitB::f` compiled once with `UnitB` as entry and
   once with `UnitA` as entry importing `UnitB` -> identical unit and source
   declaration identities, distinct linked binding scopes, appropriately
   distinct bound/context authority, and no entry-unit input to declaration
   reconstruction;
7. same name in two source units linked into one current V1 program -> distinct
   source origins but one binding-key collision that rejects before publication;
8. same name in genuinely different lexical/module binding scopes is not
   claimed as a current production capability; enable it only with a reviewed
   scope producer and new variant/schema;
9. changing the host import-unit mapping cannot create a second implicit binding
   scope for an unqualified imported declaration;
10. post-binding name lookup cannot substitute another declaration;
11. unrelated graph-node allocation does not perturb identity;
12. unrelated named declaration insertion and declaration reordering do not
   perturb existing identities;
13. one source declaration with two semantic specializations retains one source
    identity and receives two executable identities;
14. current nongeneric source uses the explicit no-substitution identity;
15. generated helper identity derives from the V5-safe executable owner, never
    V2/V4 identity or arena-generated names;
16. one interned callable semantic signature supports multiple exact declaration
    identities;
17. wrong local protocol with right semantic/declaration content rejects later
    relation reconstruction;
18. path/span/whole-file digest offered as authority rejects;
19. missing namespace, entry-unit, import-edge, binding-scope, or root authority
    fails closed;
20. anonymous top-level `_` declaration fails closed under V1;
21. complete-byte collision closure for every new domain;
22. independent reverse-order reconstruction produces identical bytes;
23. exact resource boundaries, one-over, checked overflow, 512 KiB success, and
    late-failure cleanup.

## 11. Migration compatibility

This checkpoint establishes identity authority only. It does not authorize:

```text
CallableTopology V5 publication
candidate requirements or meets
flow-occurrence authority
replacement of production V4
EffectAudit reconstruction
UsageLinearity
target/backend work
```

The eventual I2 V5 session consumes the frozen source/executable origin records
as predecessor authority. It may not repair missing identity from downstream
content.

Existing V4 artifacts remain immutable. Introduction of these versioned
declaration layers is an expected schema/declaration identity change and must be
classified explicitly during I3; it is not evidence of semantic behavior
change.

## 12. STOP condition

The only I2A deliverables are:

```text
docs/compiler/USAGE_LINEARITY_CM_I2A_SOURCE_DECLARATION_CONTRACT.md
docs/audits/USAGE_LINEARITY_CM_I2A_SOURCE_DECLARATION_REVIEW_INPUT.md
```

No Rust implementation, test fixture authority, V5 publication, EffectAudit
migration, UsageLinearity work, or backend work is authorized.

Submit this contract for adversarial review and stop. General UL-CM-I2 remains
blocked until the I2A contract is accepted and a separately authorized
implementation checkpoint proves the source identity producer.
