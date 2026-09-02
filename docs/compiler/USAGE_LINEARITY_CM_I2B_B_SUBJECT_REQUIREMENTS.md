# UL-CM-I2B-B: Private Subject-Requirement Derivation

Status: private implementation contract. It does not authorize production
`CallableTopology` V5, `EffectAudit` migration, `UsageLinearity`, or backend
work. Authority base: `loom-v0.3.2-ul-cm-i2b-a` at `4f4e7ecb`.

## Boundary

I2B-B first closes ordinary closed-indirect-call provenance, then derives one
complete pre-UL requirement for every exact supported subject origin. It
consumes only sealed MonoCat/CM, I1/I2A, and I2B-A authority. Candidate and
protocol meets, open admission, complete prospective V5 assembly, production
publication, and EffectAudit migration are deferred.

Production remains on V4 and stopped at `UsageLinearityAuditUnavailable`.

## Ordinary indirect-call provenance

For every structural occurrence of `CatEval` whose V4 edge is
`CallableEdge::Indirect`, replay the closure child through the same origin-flow
grammar used by I2B-A. The private record binds the stable owner, owner-relative
occurrence path, exact semantic protocol, one explicit protocol-use
disposition, the complete plural candidate-origin declaration set,
V5-canonical arm ordinal, exact occurrence-local origins, and a distinct
ordinary-indirect flow tag.

V4 candidates are a terminal compatibility oracle only. They cannot mint
origins. Shared nodes are replayed separately at every path. Origin sets are
strictly ordered and duplicate-free by complete canonical bytes. Local IDs,
V4 ordinals, and V4 definition bytes never enter V5 identity.

An ordinary invocation has exactly one use-site state:

```text
closed candidate knowledge -> PendingClosedMeetDeclaration
open candidate knowledge   -> OpenAdmissionRequired
```

`PendingClosedMeetDeclaration` is not a selected candidate declaration. The
plural candidate-origin declarations are provenance inputs for the later
closed meet and cannot themselves authorize the singular use. Content-only or
semantic-protocol-only declaration lookup is ambiguous whenever more than one
exact declaration contributes.

The V5 replay is sealed before the terminal V4 adapter runs. V4 and V5
candidate sequences are independently canonical: V4 orders by its own exact
topology identity, V5 orders by sealed I2A owner identity, and the adapter
bridges them only through the exact definition/I2A-owner relation. Their
ordinals need not agree and never cross identity domains.

## Supported subjects

The closed generated registry is:

```text
DirectDefinition
StaticDefinitionReference
CurryConstruction
UncurryConstruction
FixConstruction
CurrentClosureReference
TraversalProtocolProjection
```

`CurrentClosureReference` is a replay-source rule. It inherits the exact
enclosing recursive Fix/Curry origins and mints no third origin kind.
`TraversalProtocolProjection` records a declaration-bound callback protocol
reference. It is a separate reference record, not a candidate requirement or
candidate/protocol meet input. It mints no invocation, environment,
capability, lifetime, escape, result-mode, or candidate-usage field.

Every exact origin at an occurrence gets a separate requirement. Candidate
definition identity never selects a convenient rule or globally unions sites.

## Subject requirement

Every candidate-origin requirement binds:

```text
stable subject and producer/rule identities;
stable protocol declaration and semantic protocol;
invocation = Multiple; environment = Borrowed; escape = MayEscape;
capability guarantees = { duplicable: false, discardable: false };
subject-specific capture lifetime;
source-application-aware logical parameter profile and semantic result mode;
construction capture contract when local;
recursive-current authority when inherited;
cross-field disposition, complete canonical bytes, and identity.
```

Lifetime rules are:

```text
DirectDefinition / StaticDefinitionReference -> Static
nonrecursive Curry, zero captures            -> NoCaptures
nonrecursive Curry, captures                 -> CapturedEnvironment
recursive Curry / Fix                        -> CapturedEnvironment
Uncurry                                      -> NoCaptures
CurrentClosure                               -> inherited recursive construction
TraversalProtocolProjection                  -> no field minted
```

Disposition is exactly `PreUlWellFormed`, `PostUlConformanceRequired`, or
`UnsupportedInV1`. A complete, internally coherent requirement whose bounded
V1 combination is unsupported is retained as `UnsupportedInV1`; in particular,
`Multiple + Consumed` is not collapsed into a derivation error. Missing,
foreign, malformed, or contradictory authority—including unsupported capture
authority, incompatible static authority, missing source-application
authority, or missing CurrentClosure inheritance—rejects with a structured
error and publishes no requirement.

## Canonical authority and reconstruction

Use new domains for ordinary indirect invocation, requirement subject,
candidate subject requirement, traversal projection, and the complete I2B-B
root. Canonical bytes use manual tags, fixed-width little-endian values, length
framing, and complete stable predecessor bytes. Digests are indexes only;
equal digest with unequal bytes rejects.

Independent reconstruction reruns ordinary replay and requirement derivation
in reverse definition/worklist order and compares complete records, payloads,
identities, and root.

Checked counters bound ordinary occurrences, origin memberships, subject
requirements, projection records, cross-field work, canonical bytes, and
aggregate work. Tests cover exact/one-over limits, overflow, 512 KiB success
and late failure, deterministic destruction, and atomic private publication.

## Adversarial matrix

Prove at minimum:

- closed ordinary `CatEval` retains its exact construction origin;
- a shared call at two paths receives distinct occurrence identities;
- V4 cannot synthesize a missing origin;
- every listed rule is exhaustive and independently reconstructible;
- two origins yield two requirements, never one selected requirement;
- one ordinary call with two exact construction declarations retains both
  declarations while its singular use state remains
  `PendingClosedMeetDeclaration`;
- duplicate, dropped, or cross-substituted declaration/requirement bindings
  reject, and content-only declaration lookup rejects ambiguity;
- local protocol-ID renumbering preserves complete stable bytes;
- deliberately opposite V4/V5 candidate orders validate independently, V4
  mutation cannot change native V5 bytes but fails the terminal adapter, and
  V5 mutation fails independent reconstruction;
- subject, producer, declaration, protocol, profile, result, capture,
  recursive authority, lifetime, and disposition are identity-sensitive;
- allocation/worklist perturbation preserves stable bytes;
- tampered records or root reject;
- no production caller exists and V4/EffectAudit/pipeline/backend authority is
  unchanged.

I2B-B exits with per-origin requirements and projection references only. A
later private slice may derive occurrence-local candidate and protocol meets.
