# EA-4-A-R1 Bounded Implementation Review Input

## Review boundary

Review the private EA-4-A implementation at:

```text
starting contract: aabca1e01fd58b3ec6577bc5539fd2ae458b8c67
implementation:    9d6e9f0, 2960142, 76ce361
frozen EA-3E:       7d69eea54301f43cd7b71f96f12397ec9f5011c9
```

This review is limited to provenance policy, producer census, exact final-use
inventory, zero-to-many declaration/use accounting, V1 claim-shape
classification, deterministic policy staging, inapplicability groundwork,
primitive-fact isolation, budgets, transactionality, and private lifecycle.

Do not infer or review as implemented:

```text
EA-4-B completed callable/control components
EA-4-C final discharge/publication
completed behavior or evidence identities
EffectAuditedMonoCatProgram
UsageLinearityAudit
pipeline, LIR, runtime, or backend integration
```

## Exact implementation surface

Production changes are bounded to:

```text
src/compiler/effect_preparation.rs
src/compiler/effect_resolution/effect_endpoint/propagation/applicability.rs
src/compiler/effect_resolution/effect_endpoint/propagation/applicability/finalization.rs
```

Focused tests are in:

```text
src/compiler/effect_resolution/effect_endpoint/propagation/
    applicability/finalization/tests.rs
```

The A owner is a private descendant of the EA-3E applicability owner. The only
predecessor adjustment is the source guard that now permits this exact private
consumer while continuing to reject every unrelated consumer.

## Source excerpts

### Exhaustive origin domain

`finalization.rs:31-72`:

```rust
enum OriginClass {
    DeclaredProtocolContract,
    VerifiedCertificate,
    TrustedPrimitiveContract,
    ImportedVerifiedContract,
    ExplicitAdmission,
}

impl OriginClass {
    const ALL: [Self; 5] = [
        Self::DeclaredProtocolContract,
        Self::VerifiedCertificate,
        Self::TrustedPrimitiveContract,
        Self::ImportedVerifiedContract,
        Self::ExplicitAdmission,
    ];
}
```

The implementation converts the current source origin kind with an exhaustive
match and no wildcard. Review whether every current origin has exactly one
producer/verifier/profile record and whether additions fail closed.

### Private owning session

`finalization.rs:239`:

```rust
struct EffectAuditFinalizationSession {
    ea3e: Ea3eReadyOperationalProgram,
    origin_registry: Ea4OriginPolicyRegistry,
    disposition_inventory: Ea4DispositionInventory,
    claim_classifications: Ea4ClaimClassificationTable,
    staged_policy_outcomes: Ea4PolicyOutcomeTable,
    budgets: Ea4aBudgets,
    usage: Ea4aUsage,
    readiness: Ea4aReadinessWitness,
}
```

The type is private and non-Clone. Search for any raw-parts, serialization,
mutable-table, downstream-consumer, A-ready typestate, or EffectAudited minting
surface.

### Atomic preparation

`finalization.rs:477` first validates retained EA-3E, derives the A core,
derives it independently again, compares full authority, reconstructs
readiness, and only then constructs the private session. Every injectable
failure returns before a session is published.

### Declaration/use cardinality

`finalization.rs:700` reconstructs:

```text
use -> exactly one declaration
declaration -> zero or more uses
unused declaration <=> empty use preimage
```

Review especially that equal canonical protocols do not permit substitution of
distinct local declarations, occurrence-specific uses are not deduplicated,
and maximal-unknown observations never become explicit uses.

### V1 classification and staged outcomes

`finalization.rs:989` classifies retained contract shape without altering
contract bytes or making any completed-behavior decision. It then stages
outcomes in canonical `ExplicitBoundUse` byte order. Current unsupported
origins/admission are stored as policy outcomes rather than treated as A errors
or negative proofs. Complete policy records remain length framed for identity
and equality, but only their retained canonical-use bytes authorize ordering.

### Shared executable-observation classification

`applicability.rs` defines the shared typed
`InvocationExecutionAuthority` classifier consumed by both EA-3E-C use
reconstruction and EA-4-A maximal-unknown reconstruction. Review that it gives
authority to exactly one of:

```text
structural executable occurrence
detached executable fallback
detached coverage only
control-owned traversal
```

Detached coverage must not duplicate a structural occurrence. A detached-only
site must remain observable. A control-owned traversal must publish exactly one
observation at its control-manifest coordinate and no ordinary invocation
observation.

### Isolated primitive fact check

`finalization.rs:1221` validates arity, EA-1 registry/executable
consistency, derived local facts, and the existing V1 comparator. Confirm that
the function cannot create an origin record, declaration bridge, successor
authority, final disposition proof, or compiler typestate.

## Frozen producer/verifier matrix

| Origin | Producer status | Verifier status | Expected A result |
| --- | --- | --- | --- |
| declared protocol | one named non-test producer | no declaration witness | staged unsupported origin |
| verified certificate | unreachable | no payload/checker | staged unsupported origin if fixture-reached |
| trusted primitive | unreachable | no primitive/declaration bridge | staged unsupported origin if fixture-reached |
| imported verified | preservation only | preservation is not truth | staged unsupported origin if fixture-reached |
| explicit admission | unreachable | no admission policy | staged unavailable admission if fixture-reached |

The source guard is conformance evidence only. Source text and paths do not
enter the registry canonical bytes or fingerprint.

## Review questions

1. Does the owning session retain and validate the exact EA-3E authority rather
   than accepting detached tables?
2. Are all five origin variants handled exhaustively without wildcard fallback?
3. Is `insert_declared_contract` the sole named reachable non-test producer?
4. Can source scanning influence semantic identity or claim truth?
5. Is the declaration/use relation total and single-valued from uses while
   remaining zero-to-many from declarations?
6. Are maximal unknown and unused declarations represented in disjoint exact
   domains?
7. Does component-insensitive classification require all three ordered
   dimensions to be maximal while retaining Totality independently?
8. Are unsupported outcomes staged without aborting A or becoming proofs?
9. Is structural ordering deterministic from complete canonical bytes, while
   policy ordering uses only exact canonical `ExplicitBoundUse` bytes rather
   than length-framed policy records, local IDs, or map order?
10. Does the primitive checker prove only local primitive facts and never
    provenance?
11. Does independent reconstruction compare complete structures/bytes and fail
    closed on compact-digest collisions?
12. Are all resource charges checked and all failure stages transactional?
13. Can any current pipeline, optimizer, LIR, runtime, or backend consumer name
    or consume A authority?
14. Does maximal-unknown reconstruction publish exactly one observation per
    executable site and suppress detached coverage duplicates?
15. Has any completed component, behavior identity, discharge record,
    EffectAudited artifact, or UsageLinearity authority appeared prematurely?

## Crucible inventory

The 65 individually named tests are grouped as follows:

```text
001-009  exhaustive origin registry, census, canonicalization, collision
010-015  primitive fact reconstruction and provenance firewall
016-027  declaration/use preimages, partitions, maximal-unknown separation
028-035  complete/candidate/open/inapplicable staging and canonical order
036-042  component-insensitive classification and exact contract retention
043-050  fixture isolation, unsupported origins, typestate/downstream firewalls
051      all 14 exact resource limits and one-below failures
052      all 14 injected failure stages publish no session
053-054  success and late failure cleanup on a 512 KiB stack
055      complete frozen EA-3E predecessor remains accepted
056-060  structural, detached-fallback, control-owned, tamper, and multiplicity
061-065  canonical-use ordering independent of record framing and payload shape
```

The highest-value adversarial fixtures are:

```text
one declaration -> two uses
two declarations -> three uses
two local declarations with equal canonical protocol content
unsupported policy still permits successful A construction
one nonmaximal ordered dimension blocks component-insensitive classification
matching primitive facts cannot mint provenance
new non-test producer trips the census guard
no A-ready or EffectAudited type or consumer exists
structural plus detached coverage yields one executable observation
detached-only invocation yields one fallback observation
control-owned traversal yields one exact control observation
little-endian record lengths cannot override canonical-use order
reversed canonical-use order fails even when full record bytes increase
```

## Verified command record

Environment:

```text
toolchain: stable-x86_64-pc-windows-msvc
CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS=2
```

Results:

```text
focused EA-4-A-R1, serial:    65 passed
effect_resolution:           334 passed
effect_preparation, serial:  166 passed
effect_structure:             15 passed
effect_scc:                   38 passed
callable_materialization:     56 passed
default library, serial:     954 passed
all-feature library, serial: 1350 passed
LIR golden, serial:           24 passed
native JIT, serial:           67 passed
all targets:                 passed
cargo check --all-features:  passed (112 existing warnings)
```

## Required review verdict

Choose one:

```text
GO — freeze EA-4-A and proceed to EA-4-B

GO WITH BOUNDED EA-4-A REPAIR — identify an A-source or A-authority defect only

STOP — identify a contradiction that invalidates the frozen EA-4 contract
```

Do not reopen EA-4-B completed-component design or EA-4-C publication design
unless this implementation exposes concrete contradictory source evidence.
