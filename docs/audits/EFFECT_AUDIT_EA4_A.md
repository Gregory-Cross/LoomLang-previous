# EffectAudit EA-4-A-R1 Conformance Audit

Status: private provenance, producer-census, final-disposition, and V1
claim-shape authority complete; stopped before EA-4-B and EA-4-C

Starting authority: `aabca1e01fd58b3ec6577bc5539fd2ae458b8c67`
(`loom-v0.3.2-ea4-contract-c2`)

Frozen input authority: `7d69eea54301f43cd7b71f96f12397ec9f5011c9`
(`loom-v0.3.2-ea3e`)

Implementation commits:

- `9d6e9f0` — Add exhaustive EA-4 provenance and disposition authority
- `2960142` — Reconcile the EA-3E private consumer guard
- `76ce361` — Correct EA-4-A executable observations and policy order

## Result

EA-4-A adds one private, owning `EffectAuditFinalizationSession` beneath the
EA-3E-C applicability owner. The session consumes the exact retained
`Ea3eReadyOperationalProgram`, independently validates that complete source
authority, reconstructs the five-origin policy registry and frozen producer
census, reconstructs the complete declaration/use disposition inventory,
classifies retained V1 claim shapes, and stages deterministic policy outcomes.

The checkpoint deliberately publishes no compiler typestate. It does not build
completed callable/control components, behavior identities, discharge records,
an evidence manifest, an `EffectAuditedMonoCatProgram`, or any pipeline or
backend authority. Unsupported applicable claims are retained as private policy
outcomes; they do not abort A and they are not negative proofs.

## Private ownership and retained-source validation

The private owner is defined at
`src/compiler/effect_resolution/effect_endpoint/propagation/applicability/finalization.rs:239`.
It owns the exact EA-3E artifact alongside the reconstructed A tables, budgets,
usage, and readiness. It has no `Clone`, `Default`, serialization, raw-parts,
mutable-table, or downstream-consumer API.

`prepare_ea4a` (`finalization.rs:477`) first validates the complete retained
EA-3E authority. `validate_ea3e` reconstructs the C authority and readiness and
compares declarations, uses, decisions, pending obligations, inapplicable uses,
complete matches, unused declarations, and readiness as complete structures.
It does not repair, rediscover, or translate EA-3E authority.

The pre-existing EA-3E source architecture guard was narrowed after the new
private child was introduced. It now permits only `finalization.rs` and its
private test descendant to name or consume `Ea3eReadyOperationalProgram`.
Every other compiler module remains forbidden. The complete
`compiler::effect_resolution` suite proves that boundary.

## Exhaustive origin policy and producer census

`OriginClass` is an exhaustive five-variant private enum with a no-wildcard
conversion from `OperationalBoundClaimOriginKind`
(`finalization.rs:31-72`). The versioned canonical registry records three
independent axes:

| Origin | Frozen production reachability | Current verifier disposition |
| --- | --- | --- |
| `DeclaredProtocolContract` | reachable through `insert_declared_contract` | unsupported: no declaration witness |
| `VerifiedCertificate` | unreachable | unsupported: no certificate payload/checker |
| `TrustedPrimitiveContract` | unreachable | unsupported: no primitive-to-protocol declaration bridge |
| `ImportedVerifiedContract` | no new producer; bytes may be preserved | unsupported: preservation is not truth |
| `ExplicitAdmission` | unreachable | unsupported: no admission policy |

Registry construction is canonically sorted, length framed, domain separated,
and collision checked by complete canonical bytes
(`finalization.rs:580-663`). Registry order is independent of caller insertion
order.

The producer census is a frozen implementation fact, not semantic evidence.
The generic operational-bound insertion helper is module-private; the only
named non-test insertion path is `insert_declared_contract`. The architecture
guard detects any new non-test producer or changed census. Neither source paths
nor scanned source text enter the stable registry identity.

## Declaration/use and disposition authority

The final inventory is independently reconstructed from the complete EA-3E
declaration, use, decision, maximal-unknown, and unused-declaration authority
(`finalization.rs:700`). It enforces:

```text
use_to_declaration:
    every use maps to exactly one declaration

declaration_to_uses:
    every declaration has a finite zero-to-many preimage

unused declaration:
    exactly a declaration with an empty use preimage
```

The explicit-use partition is exact:

```text
ApplicableCompleteMatched
ApplicableKnownCandidateConformance
ApplicableOpenProtocolProvenance
ProvenInapplicable
```

`MaximalUnknownObservation` is disjoint from the explicit-use domain. Its
canonical identity retains stable source/coordinate and canonical-protocol
authority without including the snapshot-local protocol ID. Distinct local
declarations with equal canonical protocol content remain distinct current
authorities in memory and are never cross-substituted.

EA-4-A-R1 moves the execution-authority decision into the shared typed
`InvocationExecutionAuthority` classifier in `applicability.rs`. EA-3E-C use
reconstruction and EA-4-A maximal-unknown reconstruction consume that same
classifier. A structural executable occurrence is authoritative; its detached
coverage root is suppressed. A detached root is an executable fallback only
when no structural occurrence exists. Control-owned traversal is published
solely at the exact control-manifest coordinate. Consequently every executable
maximal-unknown site contributes exactly one observation, without treating
coverage topology as an additional execution.

The focused fixtures establish these cardinalities:

| Fixture | Declarations | Explicit uses | Required result |
| --- | ---: | ---: | --- |
| identity | 0 | 0 | empty explicit inventory |
| open explicit use | 1 | 1 | one staged open outcome |
| maximal unknown | 0 | 0 | exactly one observation per executable maximal-unknown site; fixture total follows its executable-site count |
| unused declaration | 1 | 0 | one unused record |
| known candidate | 1 | 1 | one retained pending candidate outcome |
| complete match | 1 | 1 | one closed policy outcome |
| equal canonical protocols | 2 | 2 | local authorities remain distinct |
| synthetic preimage | 1 | 2 | one declaration has two uses |
| synthetic preimages | 2 | 3 | exact two-declaration/three-use mapping |

## V1 claim-shape classification

Classification is structural and private (`finalization.rs:989`). It
preserves the exact retained contract bytes and distinguishes:

```text
ExactOrPartiallyExactV1Claim

ComponentInsensitiveV1Claim
    effects          == UnknownOrdered
    ordered_failures == UnknownOrdered
    resources        == UnknownOrdered
```

`Totality` remains separately retained and checked. A single nonmaximal ordered
dimension prevents component-insensitive classification. A does not classify
completed behavior and does not perform final comparison or discharge.

## Deterministic staged policy outcomes

Policy staging follows complete canonical `ExplicitBoundUse` byte order
(`finalization.rs:1003`, with order validation at `finalization.rs:1146`). Each
use receives one private outcome:

- proven-inapplicable uses validate the exact selected endpoint proof and stage
  `InapplicabilityValidatedForFinalization`;
- open uses stage `AdmissionAuthorityUnavailable`;
- complete and candidate uses stage `UnsupportedOrigin`, retaining candidate
  semantic core and the future completed-profile-check requirement where
  applicable.

Unsupported origin or admission authority is a policy result, not malformed A
authority. It does not abort A, create an origin proof, or enter an evidence
manifest. Structural contradictions, invalid proofs, noncanonical data,
collisions, budget failures, and injected transaction failures do abort A
without publishing a private result.

The complete policy record remains length framed and participates in policy
identity and equality, but its framing bytes are not an ordering key. In
particular, little-endian length prefixes are unambiguous framing without being
lexicographically order preserving. R1 retains each exact canonical-use byte
sequence in the staged record and validates monotonicity solely over that
field, so disposition kind, payload length, and record length cannot reorder
the source-authoritative use stream.

## Isolated primitive fact checker

`check_primitive_claim` (`finalization.rs:1221`) validates supplied arity,
the sealed EA-1 registry against executable primitive semantics, locally
derived facts, and the existing V1 comparator. A successful check means only
that the primitive facts match the supplied claim. It does not prove that a
primitive authorized a particular declaration or callable protocol, cannot
mint a claim origin, and cannot construct a successor authority.

## Resource and transaction authority

Fourteen independent resources are metered with checked arithmetic before
publication (`finalization.rs:252-418`):

| Resource | Default limit |
| --- | ---: |
| origin policy records | 5 |
| origin registry canonical bytes | 1 MiB |
| producer census records | 5 |
| declarations visited | 65,536 |
| uses visited | 262,144 |
| declaration/use relation work | 2,097,152 |
| maximal-unknown observations | 262,144 |
| unused-declaration records | 65,536 |
| claim classifications | 65,536 |
| staged policy records | 262,144 |
| inapplicability proof work | 1,048,576 |
| primitive fact reconstruction work | 1,048,576 |
| independent reconstruction work | 128 MiB |
| aggregate work | 256 MiB |

Fourteen injectable failure stages cover retained input validation through
private final sealing (`finalization.rs:420-449`). Every exact measured resource
limit succeeds and one below fails. Every injected stage publishes no private
result. Successful construction/destruction and late failure cleanup pass on a
512 KiB thread stack.

Before sealing, A reconstructs the complete core independently, compares full
structures and complete canonical bytes, then reconstructs readiness. A compact
digest is never accepted as sufficient evidence of equality.

## Focused crucible traceability

The focused private module contains 65 individually named tests:

| Contract area | Tests |
| --- | --- |
| five-origin exhaustiveness and canonical registry | 001-009 |
| isolated primitive checker and proof firewall | 010-015 |
| zero-to-many declaration/use inventory | 016-027 |
| deterministic staged policy and inapplicability | 028-035, 061-065 |
| component-insensitive V1 classification | 036-042 |
| fixture/production and downstream firewalls | 043-050 |
| all 14 budgets and all 14 transaction stages | 051-052 |
| 512 KiB lifecycle checks | 053-054 |
| frozen EA-3E predecessor acceptance | 055 |
| executable maximal-unknown observation authority | 056-060 |

## Validation record

All commands used stable `x86_64-pc-windows-msvc`,
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc`, and
`CARGO_BUILD_JOBS=2`.

| Check | Result |
| --- | --- |
| focused EA-4-A-R1 module, serial | 65 passed |
| `compiler::effect_resolution` | 334 passed |
| `compiler::effect_preparation`, serial | 166 passed |
| `compiler::effect_structure` | 15 passed |
| `compiler::effect_scc` | 38 passed |
| `compiler::callable_materialization`, serial | 56 passed |
| default library, serial | 954 passed |
| all-feature library, serial | 1,350 passed |
| all targets | passed: 954 library, 1 binary, 7 characterization, 24 LIR golden, 67 native-JIT, 2 negative-ABI, and 4 storage-legalization tests |
| focused LIR golden, serial | 24 passed |
| focused native-JIT, serial | 67 passed |
| `cargo check --all-features -j 2` | passed; 112 existing warnings |

The warning inventory was not changed as part of this bounded authority
checkpoint.

## Conformance disposition

`TARGET-PIPE-008` remains `PARTIAL_CURRENT_IMPLEMENTATION`.

EA-4-A now supplies private source-provenance policy, census, disposition, and
claim-shape authority. EffectAudit remains incomplete until EA-4-B constructs
completed callable/control behavior and EA-4-C performs final discharge,
constructs the evidence/program identities, publishes
`EffectAuditedMonoCatProgram`, and cuts the production pipeline over to that
authority.

## Explicit deferrals

Not implemented or started here:

- EA-4-B completed components, summaries, and behavior identities;
- EA-4-C final discharge, evidence manifest, program identity, and publication;
- `EffectAuditedMonoCatProgram` or any A-ready compiler typestate;
- UsageLinearityAudit;
- pipeline rewiring or removal of the production optimizer bypass;
- target signing, optimization, representation, ownership, LIR, runtime, or
  backend changes;
- new origin verifiers, proof producers, bound profiles, or endpoint producers.
