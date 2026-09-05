# UL-CM-HANDOFF-I: Callable Usage Authority V5 Implementation

Status: UL-CM-I1, UL-CM-I2A, UL-CM-I2B-A, UL-CM-I2B-B, and the corrected
private UL-CM-I2B-C-R1 implementation are frozen. UL-CM-I2B-D's C4-corrected
contract and R3 private prospective V5 topology/SCC implementation are frozen. The
initial private I2B-D implementation at `c21443d` received bounded R1 at
`77ec5e36`, the exact C4/source-conformance R2 at `a0efa20`, and the R2 package
binding at `4175d03`. The bounded R3 source at `153872c` and source-bound review
record at `bfe465e` passed immutable package review with no R4 warranted. General UL-CM-I2
publication, UL-CM-I3, UsageLinearity, and every physical/backend phase remain
unauthorized. The C2-corrected documentation-only
`UL-CM-I2-P / I3-CUTOVER` umbrella specifies the proposed atomic V5 publication
and EffectAudit predecessor migration and is approved and frozen by owner
direction. It authorizes no Rust. The narrower documentation-only
`UL-CM-I2-P-A` contract now defines the private production-shaped V5 candidate,
its exact-source and behavior witnesses, transactional preparation, resource
limits, and independent reconstruction. Its first review approved the
architecture and required bounded C1 corrections to adjunct ownership,
precommit reconstruction, and readiness accounting. Two final reviews approved
the corrected contract. `docs/audits/USAGE_LINEARITY_CM_I2_P_A_C1.md` is now
frozen and authorizes exactly one bounded private I2-P-A implementation. I3-A
and every production or physical consumer remain unauthorized.

Frozen authority:

```text
65a1560f34b93106ca56a8e4fb27f1a08e13da55
Freeze the UsageLinearity CM handoff contract
```

This checkpoint implements the frozen pre-UsageLinearity callable authority in
three separately reviewed slices. It does not reopen the UsageLinearity
umbrella contract or EffectAudit semantics.

## 1. Production boundary

Production remains:

```text
EffectAuditedCompilation
    -> UsageLinearityAuditUnavailable
```

Do not implement or publish:

- `UsageLinearityAudit` or `UsageAuditedMonoCatProgram`;
- target signing, certified optimization, representation classification, or
  ownership elaboration on the production path;
- new-source LIR, backend, JIT, or AOT authority;
- general runtime callable or dynamic-dictionary admission;
- generated Borrowed parameters or BorrowedFrom results;
- recursive-AVS capability solving.

## 2. Reviewed implementation slices

### UL-CM-I1 — private V5 semantic substrate

Implement and independently reconstruct:

1. `StableSemanticObjectIdentityV1`;
2. `CallableSemanticProtocolIdentity`;
3. `StableCallableOwnerDefinitionIdentityV5`;
4. `StableCallableProtocolDeclarationIdentity`;
5. `TopologyBoundCallableProtocolRefV5`;
6. `StableSourceApplicationConventionIdentity`;
7. `SemanticParameterUsageProfileV1`;
8. `SemanticResultUsageMode`;
9. `CallableConstructionCaptureContractV1`;
10. producer and generated-rule identities;
11. complete-byte collision closure and bounded lifecycle authority.

I1 is a private shadow derivation only. It must not replace, mutate, annotate,
or become a dependency of production V4 `CallableTopology` publication. No
downstream phase consumes I1 authority. Stop for review after I1.

### UL-CM-I2 — V5 requirements and topology publication

Only after I1 acceptance, implement occurrence-local candidate requirements,
stable flow occurrences, field-specific generated requirements, candidate and
protocol meets, cross-field validation, V5 references and canonical topology,
and the sole production V5 CallableMaterialization publication.

V4 then ceases to be selectable production authority. Historical V4 machinery
may remain only for private regression comparison. Stop for review after I2.

### UL-CM-I2A — stable source-declaration authority

The accepted I2A correction is implemented as a predecessor-only authority
slice before general I2. Its explicit host manifest supplies a semantic source
namespace, an entry logical unit, and exact import-edge-to-logical-unit
mappings. Physical paths remain lookup and diagnostic inputs only.

The implemented preservation chain is:

```text
SourceCompilationIdentityContextV1
    -> parsed source root origin
    -> bound declaration authority in one linked-compilation scope
    -> categorical root origin
    -> monomorphic executable origin
    -> private V5 callable-owner shadow input
```

The path-only compatibility APIs do not synthesize I2A authority. Atomic graph
merge carries source-root authority with copied roots. The binder issues the
contextual bound authority once, and later phases preserve it without name
re-resolution.

`SourceDeclarationKindV1::NamedRootFunction` is issued before
monomorphization and remains distinct from executable `DefinitionKind`.
Reclassification from `Function` to `GlobalInitializer` therefore cannot flow
back into source-declaration or executable-lineage identity. The exact later
executable kind remains a separate field in the private V5 owner grammar.

I2A supports only the current explicit
`MonomorphicNoSubstitutionV1` specialization producer. Generic substitution
producers and multiple executable specializations remain part of general I2;
I2A does not fabricate them.

The frozen specialization identity grammar nevertheless contains a sealed
`ExplicitSemanticSubstitutionV1` form over dense ordered semantic-parameter
coordinates and stable semantic-object identities. Its constructor exists only
under `cfg(test)`, no production source/compiler phase references it, and
production module validation rejects it. The private verification proves that
distinct substitutions preserve one source declaration while producing
distinct specialization and executable identities. This is identity-layer
future separation, not generic monomorphization.

Independent validation reconstructs the context and every required source,
bound, specialization, and executable record in reverse stable order. Complete
canonical bytes are authoritative over fingerprints. Resource counters cover
source units, import edges, declarations, binder records, binding scope,
specializations, identity work, canonical bytes, aggregate work, and lexical
depth; construction and replay pass the 512 KiB stack crucible.

I2A is deliberately nonauthoritative to production V4 and EffectAudit. The
controlled source crucible proves identical V4 EffectAudit program identity,
evidence manifest, and readiness with and without I2A, while exercising the
real source-issued records only through the private V5 shadow validator.

Implementation authority:

```text
f2bb6a31acc8ba4961d5752900e6f78477d913d2
Implement stable source declaration authority

e827317684b0e2130d97ef4947c68897808c3e1c
Prove source specialization identity multiplicity
```

### UL-CM-I2B-A — private origin-aware candidate replay

V4 publishes exact candidate definitions and dense arm ordinals, but it has
already erased which exact construction produced a helper at one callable-flow
occurrence. I2B-A therefore replays candidate flow independently from sealed
MonoCat/CM relations and the real I2A/I1 owner/construction authority.

The private replay retains exactly the complete occurrence-proven direct,
construction, and inherited recursive-current subjects for a closed candidate,
plus stable flow-occurrence identities and a canonical replay root. Candidate
definition identity does not mint a direct origin. Current construction flows
therefore contain only their exact construction subjects; static references
remain distinct construction identities and CurrentClosure inherits enclosing
recursive-construction origins. The replay never scans globally by helper
definition and does not import V4 candidate sets as provenance. Unproved source
or returned callable origins remain open.

Origin erasure is permitted only after the complete native replay records and
root have been sealed, and must then reproduce the exact V4
candidate-definition/ordinal projection. V5 candidate-arm ordering comes from
stable I2A/V5 owner bytes; V4 ordinals and V2 definition bytes are terminal
comparison data only. Independent reconstruction uses the opposite
deterministic worklist order and compares complete records and bytes. The
C0/C1 crucible proves `{C0}`, `{C1}`, and `{C0,C1}` at U, V, and W,
respectively. Adding a synthetic direct origin at construction-only U rejects
independent reconstruction even though both sets erase to the same V4
candidate definition.

I2B-A remains private test-only shadow authority. It does not change V4 bytes,
publish V5, migrate EffectAudit, or implement candidate requirements and meets.
See `docs/compiler/USAGE_LINEARITY_CM_I2B_A_ORIGIN_REPLAY.md`.

Implementation authority:

```text
c0e0b964e1447cb7cd91540cdc06c6eeb576df60
Replay callable candidate origins privately

77f4c0d51390796169aebcccfd328debc27714e9
Prove I2B-A origin and projection authority

7c480daac3700415f84df3e6ab336066b81aad21
Make I2B-A origins occurrence-proven

5727a1d120007b7715e94586b407d89fc54ded30
Separate I2B-A candidate order authorities
```

### UL-CM-I2B-B — private subject-requirement derivation

I2B-B extends the occurrence-sensitive replay to ordinary indirect `CatEval`
sites. The closure child is replayed before V4 comparison; a closed call retains
the exact direct/construction origin set at each structural occurrence, while
open calls remain open. V4 closed candidates are consulted only by the terminal
compatibility adapter.

Because one local callable protocol coordinate can be shared by distinct exact
declarations, ordinary invocations retain the complete canonical
candidate-origin declaration set proven by their origins. That plural set is
provenance, not the singular protocol-use declaration. A closed ordinary use is
explicitly `PendingClosedMeetDeclaration`; an open use is
`OpenAdmissionRequired`. Traversal projections likewise produce one separate
declaration-bound reference per exact contributing declaration and do not mint
candidate requirement or meet fields. Local protocol IDs never select a
declaration by themselves.

Native V5 ordinary replay seals before the terminal V4 comparison. V4 and V5
candidate sequences are independently canonical and may have opposite orders;
the adapter relates them only through the exact definition to sealed I2A-owner
mapping, never by cross-domain ordinal equality.

The private subject derivation constructs independently reconstructible
requirements for direct definitions, static references, Curry, Uncurry, Fix,
and CurrentClosure references. CurrentClosure is a replay-source rule: each
record binds the exact CurrentClosure occurrence and one exact inherited
recursive Fix/Curry construction, without minting a new flow-origin variant.
Traversal projections mint no candidate usage field.

Each occurrence origin maps to exactly one separately retained subject
requirement. The requirement binds the exact subject, producer rule, stable
declaration, semantic protocol, source-application parameter profile, result
mode, invocation/environment/capability/lifetime/escape fields, applicable
construction capture contract, applicable recursive-current authority, and
cross-field disposition. I2B-B does not combine these requirements.

Canonical records use new domain-separated identities, complete bytes,
collision closure, checked resource budgets, deterministic ordering, reverse
reconstruction, and 512 KiB success/late-failure lifecycle tests. Shared-call,
open-call, multi-origin, declaration multiplicity, allocation perturbation,
tamper, and production-firewall crucibles pass.

See
`docs/compiler/USAGE_LINEARITY_CM_I2B_B_SUBJECT_REQUIREMENTS.md` and
`docs/audits/USAGE_LINEARITY_CM_I2B_B_SUBJECT_REQUIREMENTS_REVIEW_INPUT.md`.

Production V4, EffectAudit identities, the UsageLinearity cutoff, and all
physical/backend authority remain unchanged.

Implementation authority:

```text
faa7b1b
Derive private callable subject requirements

7439d04
Prove ordinary invocation declaration roles
```

### UL-CM-I2B-C — private candidate-definition and protocol meets

I2B-C consumes the sealed occurrence-local I2B-B requirements and derives one
candidate-definition meet per exact closed candidate followed by one complete
closed-use protocol meet. Candidate-stage failures remain complete nested
evidence and are lifted into one closed-use `NoCommonProtocol` authority; they
are not silently filtered or simplified. Open uses remain open.

The bounded R1 repair independently reconstructs candidate and closed-use
no-common records from their complete contributors and observations, meters the
entire reverse reconstruction before readiness publication, and compares full
canonical authority rather than digest-shaped records. V4 remains a terminal
projection after native private authority seals. Production V4, EffectAudit,
the UsageLinearity cutoff, and every physical/backend phase are unchanged.

Frozen authority:

```text
30e5a1a7f02f3841f8524d99e5abd1a611e32030
Harden private callable no-common validation

b91c30949ae14521b3e314f214eeb8fd0ca0d538
Document the private I2B-C-R1 repair

ea3071dee4727c952273092d25318f64390188b7
Freeze private I2B-C-R1 conformance

loom-v0.3.2-ul-cm-i2b-c
```

See
`docs/compiler/USAGE_LINEARITY_CM_I2B_C_CANDIDATE_PROTOCOL_MEETS.md` and
`docs/audits/USAGE_LINEARITY_CM_I2B_C_R1_FREEZE.md`.

### UL-CM-I2B-D — private prospective topology and SCC authority

I2B-D now has a bounded-R3 private implementation behind the existing
shadow-validation firewall. Its C4-corrected contract and implementation cover
the exhaustive current V5 call-site taxonomy, independently derived explicit
direct-call actual authority, exact actual/formal comparison, behavior-only
graph/open-dependency identities, typed iterative SCC and condensation
reconstruction, and one complete assembly core shared by eligible and blocked
results. The implementation does not publish a topology or successor typestate.

Current V1 direct calls bind the exact callee-owned generated-definition
`TopologyBoundCallableProtocolRefV5`; an explicit D declaration-producer bridge
relates that retained I1 declaration to the D code-target namespace. They never
generate an I2B-C closed-use declaration or select by local signature/content
equality. Categorical elaboration and monomorphization now preserve the source
logical-application boundary. Actual arguments use a distinct D call-boundary
identity derived solely from call-site and argument semantic authority, never
from the target owner, kind, formal count, or domain. Zero arguments, one
explicit `Unit`, one packed product, and multiple logical actuals therefore
remain distinct before formals are consulted. Actuals are then validated
against formals as an exact match, a canonical adapter request, or Error. The
edge/cardinality matrix is exhaustive.

Direct authority separately retains the executing definition interface and the
invoked callable-value subject. Current-closure invocation therefore keeps all
exact inherited recursive constructions, their protocol/capture authority, and
the recursive-current lifetime requirement. A pre-rule application record and
total usage-outcome sum represent rule-unavailable calls without fabricating a
successful usage relation. Application mismatch uses a total exact/adapter/
error decision procedure.

The graph answers only which runtime calls may occur, where, and through which
language call form. Provenance, usage requirements, meet outcomes, admission,
and blockers remain separate relations. Requirement incompatibility therefore
cannot erase a candidate edge or falsely prove recursion absent.

R3 retains R2's frozen nineteen-family section grammar and completes its typed
membership. Family 3 contains definition, construction, ordinary-use, and
traversal-use declarations/references; family 4 contains their exact producer
roles. All nineteen families are independently enumerated without calling the
production family constructor. Ordered
pre-condensation SCC-record identities and condensation authority enter the
core separately; the retained final SCC identity is independently rederived and
excluded from core bytes. Open SCC references retain only source-member and
open-dependency authority. Ordinary and traversal V4 candidate sequences are
both normalized through exact I2A V5-owner relations and compared as canonical
sets, so V4 ordering cannot seed or validate V5 ordering.

Missing, foreign, malformed, or contradictory predecessor authority is an
error. The common core owns one complete sealed A/B/C predecessor bundle and
encodes its D-native families once in fixed typed order. Complete but
unsupported V1 rules produce canonical blockers derived from that sealed core.
The successful prospective root, blocked assembly, graph, SCC authority,
condensation, semantic assembly core, readiness, and V4 correspondence use
separate identity domains. Pre-condensation SCC records make the condensation
tie key noncircular; typed external references carry entry ordinal zero;
semantic core identity excludes validation adjuncts and blockers. Complete
derived indexes, a canonical readiness record, and a canonical reconstruction
witness are retained as inseparable validation adjuncts outside the core and
independently rebuilt. Native
eligibility seals before independent reconstruction and the terminal exact,
bidirectional V4 projected-topology comparison. Both eligible and blocked roots
bind the same exact eligibility-profile identity. Final SCC authority is a
retained, independently checked derivation over graph, pre-condensation records,
and condensation authority.

Registry-dependent derivation and policy-dependent eligibility use distinct
profiles. The rule/adapter registry and matching-semantics derivation profile
enters the common core and every direct outcome; negative RuleUnavailable binds
a complete empty matching-producer census. Only the eligibility-policy profile
remains outside the core and binds both final roots. The V1 eligibility floor
cannot reclassify incomplete authority as publishable. Adapter execution remains
unavailable pending a separate adapted-application derivation contract.

Independent R3 validators first semantically reconstruct the complete owned
A/B/C predecessor, then check typed bidirectional graph/cross-relation indexes,
exact direct-outcome registry semantics, blocker completeness, the V1
eligibility hard floor, all nineteen core families, retained adjuncts, and the
retained SCC derivation. Transaction-local typed indexes replace repeated
semantic scans; matching charges every producer examined, sorting is precharged
by a checked deterministic bound, and reconstruction/V4 comparison meter
actual nested walks, lookups, projection encoding, and complete-byte comparisons
with checked arithmetic. The V1 schema intentionally exposes one accepted
eligibility profile; no two-valid-profile runtime crucible is claimed.

See
`docs/compiler/USAGE_LINEARITY_CM_I2B_D_PROSPECTIVE_TOPOLOGY_V5.md` and
`docs/audits/USAGE_LINEARITY_CM_I2B_D_CONTRACT_REVIEW_INPUT.md`. The bounded
implementation evidence is recorded in
`docs/audits/USAGE_LINEARITY_CM_I2B_D_IMPLEMENTATION_REVIEW_INPUT.md`.

Private I2B-D-R3 Rust at `153872cfe63d703a75f664dc4e3ba2a022da4b6c` is
approved and frozen after immutable source-package review. The source-bound
execution record is `bfe465e232438a3b1442d1e5f74585c23e3efa9c`; the final
disposition is recorded in
`docs/audits/USAGE_LINEARITY_CM_I2B_D_R3_FREEZE.md`.
Production remains V4 and stops at
`UsageLinearityAuditUnavailable`; implementation completion does not authorize
V5 publication or the I3 predecessor migration.

### UL-CM-I3 — EffectAudit predecessor reconstruction

Only after I2 acceptance, rerun/reconstruct EA-1 through EA-4 over V5, validate
the exact predecessor binding, compare controlled V4/V5 operational semantics,
mint a fresh `EffectAuditedProgramIdentity`, and preserve the structured
UsageLinearity cutoff. Do not change EffectAudit semantic rules. Stop for final
review after I3 and do not begin UL-A.

The proposed atomic production boundary, exact-source envelope versus
behavior-only operational authority, aggregate-envelope versus local-slice
identity boundary, affected behavior closure, complete typed-source continuity,
version-neutral operational-equivalence projection, private preparation
sequence, and no-dual-path rule are specified in
`docs/compiler/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md`. The latest bounded
review record is
`docs/audits/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER_C2.md`.
These documents are documentation-only. The umbrella is approved and frozen.
The current review target is
`docs/compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md`;
its C1 correction record is
`docs/audits/USAGE_LINEARITY_CM_I2_P_A_C1.md`. That corrected contract is now
approved and frozen; private I2-P-A implementation is the sole authorized next
checkpoint.

## 3. Mandatory V5-safe owner identity

The current V2 `CanonicalDefinitionIdentity` is prohibited as a V5 owner seed.
Its grammar includes display/name and source-provenance path/offset authority,
and generated origins transitively include V4 protocol authority. Determinism
does not make that grammar admissible for V5.

I1 must introduce an equivalent of:

```text
StableCallableOwnerDefinitionIdentityV5
```

For a source/user definition, derive it from stable semantic/bound declaration
authority, never filesystem path, raw `DefId`, or debug/display name alone.

For a generated definition/helper, derive it from:

```text
exact V5-safe owner identity
+ owner-relative construction occurrence
+ construction kind
+ frozen semantic creation authority
```

Never include V4 protocol/requirement bytes, blanket CM usage fields,
protocol-level capture modes, topology identity, arena/insertion order, source
filesystem path, or raw arena-local IDs.

Generated origin chains are resolved iteratively from grounded stable origins.
Ungrounded cycles, ambiguous owners, duplicate coordinates, or missing origin
authority reject.

The dependency DAG is strictly:

```text
V5-safe owner identity
    -> stable construction occurrence
    -> protocol declaration / flow occurrence authority
    -> V5 requirement authority
    -> V5 topology
```

There is no reverse topology dependency.

## 4. Stable semantic-object identity

I1 must implement a sealed canonical encoder equivalent to:

```text
StableSemanticObjectIdentityV1
```

The first grammar covers exactly:

```text
Unit
I64
Bool
Product(ordered child identities)
Sum(ordered child identities)
Callable(stable V5 semantic callable authority)
```

It excludes raw `SemanticObjectId`, raw `CallableEntrySignatureId`, V4
`CanonicalCallableProtocolIdentity`, legacy `OwnershipConvention`, and blanket
protocol requirement bytes.

Callable leaves use extensional V5 callable semantic content. Where a relation
requires declaration-sensitive authority, the declaration reference remains a
separate field and must be resolved from exact context; the semantic-object
encoder must not select one declaration from an interned local signature.

Encoding is iterative, deterministic, length-framed, domain-separated, and
bounded. Missing children, cycles in the currently finite grammar, unsupported
objects, digest collisions with unequal bytes, and semantic/local mismatch
reject.

## 5. Protocol content, declaration, and local coordinate

Keep distinct:

```text
CallableSemanticProtocolIdentity
StableCallableProtocolDeclarationIdentity
CallableEntrySignatureId
```

One interned local signature may participate in multiple exact declaration
relations. A global one-to-one
`CallableEntrySignatureId -> StableCallableProtocolDeclarationIdentity` map is
forbidden.

Every executable V5 relation instead carries:

```text
TopologyBoundCallableProtocolRefV5 {
    local,
    declaration,
    semantic,
}
```

Validation proves that the local coordinate resolves the semantic content, the
declaration belongs to the exact producer/value/construction relation, and the
semantic bytes match. Equal semantic bytes do not merge declarations.

Compiler-generated declaration identity binds the V5-safe owner plus exact
owner-relative creation coordinate and producer/rule schema. Source, builtin,
and imported producers remain unavailable until an exact frozen producer exists.

## 6. Source application and parameter profile

`StableSourceApplicationConventionIdentity` derives from exact semantic
signature/elaboration authority and distinguishes zero logical parameters, one
logical Unit parameter, one logical product-valued parameter, and multiple
logical parameters represented through the source application convention.

The hidden closure environment is not a logical parameter. Product-tree
flattening alone cannot reconstruct logical arity. The implementation binds the
exact declaration kind, `user_parameter_count`, semantic parameter construction,
and rule schema, then round-trips the exact semantic domain.

`SemanticParameterUsageProfileV1` binds the convention, logical count, and for
each dense ordinal the stable semantic-object identity and generated mode:

```text
Trivial  -> supported Unit/I64/Bool and recursively trivial Product/Sum
Consumed -> supported nontrivial object
Borrowed -> no current generated producer
```

Legacy ownership, representation, ABI, RC, and machine copyability are not
producers. Recursive/opaque/future AVS objects without a frozen rule reject.

The V1 meet later requires exact convention, arity, per-ordinal object, and
per-ordinal mode equality. I1 implements the substrate but not the meet.

## 7. Result mode and ordinary generated rule

Current generated result modes are whole-codomain `Trivial` or `Produced`.
`BorrowedFrom` exists in the semantic grammar but has no producer and may never
be inferred from physical aliasing.

The reviewed ordinary callable rule remains:

```text
invocation = Multiple
environment = Borrowed
escape = MayEscape
guarantees_duplicable = false
guarantees_discardable = false
```

Every field binds the exact generated V1 rule identity. The current blanket
record cannot be mechanically converted into proof.

## 8. Capture and recursive-current substrate

Current Curry captures use `CurryCaptureByValueV1` and bind exact V5-safe
construction identity, dense capture ordinal, canonical lexical/environment
source, projection path, and `ByValue`. Borrowed capture has no producer.

The semantic lifetime rule is `RecursiveCurrentLifetimeV1`:

```text
Fix                                       -> CapturedEnvironment
sealed recursive Curry, any capture count -> CapturedEnvironment
nonrecursive Curry, zero captures         -> NoCaptures
nonrecursive Curry, nonzero captures      -> CapturedEnvironment
Uncurry                                   -> NoCaptures
direct/static definition                  -> Static
```

`CurrentClosure` inherits the exact enclosing recursive construction and mints
no independent authority. Recursion is selected by sealed recursive-site,
construction, and helper authority—not capture count, discovered helper
contents, closure planning, RC, or layout.

When one helper is reachable from multiple recursive constructions, retain the
complete canonical compatible origin set. One origin inherits directly;
multiple compatible origins retain all origins under a deterministic
recursive-current requirement identity; incompatible origins are
`NoCommonProtocol`/unsupported; missing origin rejects. Helper `DefId` equality
never erases construction provenance.

## 9. I1 production non-authority gate

For a controlled corpus, before and after I1 require byte-for-byte equality of:

```text
production CallableTopology V4 canonical bytes and fingerprint
published CanonicalDefinitionIdentity V2 bytes
published CanonicalCallableProtocolIdentity V4 bytes
CallableMaterialized artifact identity
EffectAuditedProgramIdentity
EffectAudit semantic projections
pipeline UsageLinearityAuditUnavailable result
```

I1 must not change an existing production byte, typestate, failure, or
EffectAudit result. Its private derivation is invoked only by focused I1 tests
or an equally nonauthoritative private validation harness. I2 is the first slice
allowed to make V5 production-authoritative.

## 10. Canonical encoding and reconstruction

All new identities use explicit domain/version headers, manual tags,
fixed-width little-endian integers, length framing, canonical stable ordering,
and complete canonical bytes. Fingerprints are collision-checked indexes only.

Independent reconstruction may share primitive byte-writing helpers but not the
authoritative traversal, ordering, memoized results, or stored canonical bytes.
Tampering with bytes, fingerprint, owner, protocol declaration, semantic object,
application convention, capture, producer, or rule identity rejects.

No public raw-parts constructor, caller-authored canonical bytes, unchecked
fixture authority, `Default`, deserializer-to-authority path, feature bypass, or
V4/V5 production selector is permitted.

## 11. I2/I3 retained contracts

I2 later owns occurrence-local candidate origins, flow occurrence identity,
field-specific meets, cross-field validation, open-protocol rejection, canonical
V5 topology, atomic publication, and independent reconstruction. It must never
globally union all constructions sharing a helper definition.

I3 requires semantic and operational equality. Identity-byte equality is
required only for layers whose frozen grammar intentionally excludes every
changed predecessor field. Every difference is classified as:

```text
ExpectedSchemaIdentityChange
ExpectedDeclarationIdentityChange
ExpectedPredecessorBindingChange
UnexpectedBehaviorIdentityChange
UnexpectedSemanticProjectionChange
```

Unexpected effect, failure, resource, control, endpoint, or semantic projection
change blocks publication. An identity may change when its frozen grammar
intentionally binds newly versioned definition/predecessor authority; the report
must expose the exact transitive byte dependency rather than assume equality or
inequality.

## 12. Resources and lifecycle

Use the frozen V1 per-category and aggregate limits with checked arithmetic.
Each operation contributes once to the aggregate. Counters and peaks are
readiness-only. Exact-limit, one-over, checked overflow, and aggregate-only
overflow tests are mandatory.

Construction, independent reconstruction, failure cleanup, and destruction are
bounded-stack. Tests run on a 512 KiB stack for success and late failure.
Failure publishes no V5 or EffectAudited successor.

## 13. I1 mandatory crucibles

I1 covers the applicable frozen handoff crucibles plus:

1. one interned local callable signature participates in two distinct stable
   declaration relations without collapse;
2. declaration identity is invariant under local allocation order;
3. same semantic object under arena renumbering has identical stable bytes;
4. callable-valued semantic objects never select a declaration from local
   interning;
5. V5 owner identity excludes source path, offsets, display-only identity, V4
   protocol bytes, and arena coordinates;
6. generated owner chains resolve iteratively and reject ungrounded cycles;
7. zero parameters differs from one Unit parameter;
8. one product-valued parameter differs from multiple parameters represented by
   a product convention;
9. recursive zero-capture Curry differs from equivalent nonrecursive Curry;
10. capture contracts bind exact construction and preserve semantic protocol
    identity independence;
11. digest-equal/full-byte-different content rejects for every new identity;
12. stored-authority tampering fails independent reconstruction;
13. exact budgets, one-over, aggregate overflow, and 512 KiB lifecycle pass;
14. all production V4/EA bytes and the UsageLinearity cutoff remain identical.

Record an exact test-index mapping in the I1 audit.

## 14. I1 validation and review output

Use:

```text
stable-x86_64-pc-windows-msvc
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS=2
```

Run formatting, the canonical manifest check, diff checks, focused semantic
signature/CM/I1 tests, default and all-feature library tests, LIR goldens,
native-JIT regression, and the production/backend compile-fail firewalls needed
to prove V4 non-authority. Record exact counts.

Create:

```text
docs/audits/USAGE_LINEARITY_CM_HANDOFF_I1_REVIEW_INPUT.md
```

It must contain starting and implementation commits, exact changed paths,
source evidence, API/type surface, canonical grammar, producer matrix, resource
counts, crucible mapping, validation counts, unsupported cases, and pipeline
firewall status.

After I1, stop. Do not begin I2 before adversarial acceptance.
