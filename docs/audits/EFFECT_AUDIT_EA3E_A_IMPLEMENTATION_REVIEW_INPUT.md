# EA-3E-A Bounded Implementation Review Input

Implementation commits: `769e57f`, `3381942`, `6910543`, `52ff4bd`

Base and contract tag commit:
`21ff863b42c771e665efd73ff20d7c430b939518`
(`loom-v0.3.2-ea3e-contract-c2`)

Normative contract:
`docs/compiler/EFFECT_AUDIT_EA3E_ENDPOINT_REFINEMENT.md`

This package is bounded to private EA-3E-A machinery. It does not claim
source-wide propagation, use applicability, EA-4 discharge, a production
typestate, or a downstream consumer.

## Profile identity and production registry

Source: `src/compiler/effect_resolution/effect_endpoint.rs:92-188,276-386`.

```rust
struct EndpointSemanticsProfileIdentity {
    kind: EndpointProfileKind,
    canonical_bytes: Box<[u8]>,
    fingerprint: EndpointFingerprint,
}

fn production_v1(...) -> Result<Self, EndpointAnalysisError>
fn encode_profile(...)
fn EndpointWitnessRegistry::production(...)
```

The bytes contain the explicit domain/version, all frozen schema identities,
and the complete ordered producer list. Production always encodes an empty
list and validates it. No production constructor accepts producers or
witnesses.

The fixture capability and producer identity are `#[cfg(test)]` at lines
`83-84,154-165`; fixture profile and registry construction are also test-only
at lines `114-142,302-341`.

## Fact algebra and transfer tables

Source: `src/compiler/effect_resolution/effect_endpoint.rs:388-578`.

```rust
fn refine_reachability(...)
fn refine_continuation(...)
fn predecessor_reachability(...)
fn sequence_suffix_reachability(...)
fn choice_continuation(...)
```

The tables explicitly handle every stored fact state. Conflicts are structured
errors, Unknown is conservative, and Unresolved cannot publish.

## Payload-complete conclusion identity

Source: `src/compiler/effect_resolution/effect_endpoint.rs:190-255`.

`EndpointConclusionKey::canonical_bytes` encodes the fact domain, exact
subject, complete fatal payload identity, stable current-artifact coordinate,
and optional control-outcome identity. Fingerprints are collision checked
against complete bytes.

## Support hypergraph

Source: `src/compiler/effect_resolution/effect_endpoint.rs:580-772`.

```rust
struct EndpointSupportHyperedge { ... }
struct EndpointSupportHypergraph { ... }
```

Sealing validates every semantic rule instance, premise arity/order, witness
binding, resource charge, duplicate, and canonical byte sequence. Independent
validation reseals from semantic records rather than trusting stored indexes.

## Simple paths and proof height

Source: `src/compiler/effect_resolution/effect_endpoint.rs:774-1041`.

`PendingProofOccurrence.path` is the explicit per-path conclusion set. Candidate
expansion rejects a repeated key. Proof validation is a fixed-point over the
flat arena and requires every premise to have smaller height than its
conclusion.

## Canonical proof encoding and maximal interning

Source: `src/compiler/effect_resolution/effect_endpoint.rs:1043-1256`.

```rust
fn select_canonical_candidate(...)
fn canonicalize_partial(...)
fn encode_candidate_node(...)
```

Every completed physical candidate is canonicalized before ranking. Complete
canonical node bytes are interned maximally, reachability from the selected
root determines the unique-node count, and root bytes include the exact
canonical root content.

## Global rooted-DAG minimization and independent validation

Source: `src/compiler/effect_resolution/effect_endpoint.rs:860-1041,1258-1322`.

The rank is `(height, whole-root unique node count, complete root bytes)`.
Enumeration considers all finite simple premise combinations. Validation
reconstructs the stored graph, reruns candidate selection, and requires exact
rank and complete byte equality. Tests 033-039 include physical-sharing,
worklist-order, locally-larger/shared-premise, and tamper crucibles.

## Multi-path endpoint-outcome arena

Source: `src/compiler/effect_resolution/effect_endpoint.rs:1324-1402`.

The flat typed arena retains Empty, Outcome, Seq, Choice, Repeat,
CallableEquation, ControlEquation, and Unknown. Its iterative validator rejects
cycles, empty choices, and fatal/divergence outcomes without an accepted proof.

## Exact production identity path

Source: `src/compiler/effect_resolution/effect_endpoint.rs:1404-2369`.

```rust
struct EndpointSourceBinding { ... }
struct Ea3dSemanticSnapshot { ... }
struct EndpointRefinementTransaction { ... }
```

`EndpointSourceBinding::capture` validates the retained EA-3D route and creates
the exact semantic snapshot. `validate` reconstructs it independently and
compares complete content. The transaction consumes one EA-3D object, creates
its production profile internally, takes the explicit empty-support fast path,
and publishes only Unknown facts/outcomes. There is no general proof search on
the production path.

The compact source identity at lines `1540-1570` is an index hint only. Exact
snapshot equality at lines `1514-1538` is authoritative.

Stable current-artifact coordinate construction is at lines `1784-2207`.
`CurrentArtifactEndpointIndex` retains raw typed IDs only for snapshot lookup.
`production_coordinates`, `stable_definition_identities`,
`stable_expression_access_paths`, and `encode_control_manifest_coordinate`
construct canonical bytes from stable definitions, owner-relative access
paths, exact arm/region identity, and semantic control occurrences. No raw
definition, MonoCat, resolved-expression, control-equation, or SCC ID enters
those bytes.

## Budgets and failure injection

Source: `src/compiler/effect_resolution/effect_endpoint.rs:2214-2567`.

Nineteen separately named resources and aggregate work are charged with
checked addition. `EndpointRefinementFailureStage` exposes twelve test-only
injection boundaries through the private constructor. No injected failure can
return a partial transaction.

## 512 KiB lifecycle and architecture firewalls

Source: `src/compiler/effect_resolution/effect_endpoint.rs:4207-4252`.

Tests 073-074 run production success/drop and late failure cleanup on a 512 KiB
thread stack. Test 046 covers the deep proof path on the same bound. Test 075
scans the bounded module for public transaction authority, partial typestates,
backend dependencies, and pipeline consumption.

The sole production registration is the private child module declaration at
`src/compiler/effect_resolution.rs:34-35`. Test-only EA-3D fixture helpers have
`pub(super)` visibility only inside the parent test module; they do not widen
production authority.

## Focused evidence

Exact command:

```text
cargo +stable-x86_64-pc-windows-msvc test --lib \
  compiler::effect_resolution::effect_endpoint::tests -j 2 \
  -- --test-threads=1
```

Result: 89 passed; 0 failed.

Zero-proof production evidence is tests 047, 053, 054, and 072. Exact EA-3D
identity evidence is tests 049, 056, and 060-068. Atomicity is tests 076-087.
Canonical source-coordinate evidence is tests 088-089 at lines `4254-4601`.
Test 088 proves equal conclusion, support, rooted proof bytes, and rank across
different `DefId`, `MonoCatId`, and fully renumbered resolved-expression IDs.
Test 089 independently renumbers control-equation and SCC-local IDs. The
production transaction and all of its fields remain private.

## Review questions

1. Can any production path construct a nonempty witness registry or positive
   support root?
2. Does any compact digest substitute for complete EA-3D, profile, support, or
   proof bytes?
3. Can a conclusion key repeat on one premise path?
4. Is node count computed only after maximal complete-content interning?
5. Can local per-premise minimization displace the globally smallest rooted
   DAG?
6. Can any EA-3D summary, effect, failure, totality, obligation, control, bound,
   or index change across the production transaction?
7. Can any A failure expose a partial object or production typestate?
8. Does any pipeline, EA-4, LIR, runtime, or backend module consume A authority?

## Explicit deferrals

- live source-wide endpoint propagation and projections: EA-3E-B;
- complete bound-use replay, applicability, and publication: EA-3E-C;
- obligation discharge and sealed EffectAudited authority: EA-4;
- UsageLinearityAudit, signing, optimization, representation, ownership, LIR,
  runtime, and backend work: unchanged and out of scope.
