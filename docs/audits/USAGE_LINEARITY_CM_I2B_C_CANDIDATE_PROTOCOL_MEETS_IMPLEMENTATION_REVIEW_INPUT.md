# UL-CM-I2B-C Implementation Review Input

Status: bounded private I2B-C-R1 repair complete; stop for adversarial review
before CallableTopology V5 publication, EffectAudit migration, or
UsageLinearity implementation.

## Authority and scope

| Item | Authority |
| --- | --- |
| Entry tag | `loom-v0.3.2-ul-cm-i2b-b` |
| Entry commit | `f581032597afa6e3735ea44eb89cc21244c255d7` |
| I2B-C contract lineage | `9b94962`, `0aa29b2`, `0e903ea` |
| Frozen I2B-C contract | `1d4be8d` |
| I2B-C implementation | `e3382e917f22960951f71e9df5bcc6bb076a422f` |
| I2B-C-R1 source and crucibles | `30e5a1a` |
| Toolchain | `stable-x86_64-pc-windows-msvc` |
| Target directory | `C:\\Users\\gregg\\Loom-target-compiler-msvc` |
| Build jobs | `2` |

I2B-C is a private, test-only shadow derivation. Production still publishes
`CallableTopology` V4, EffectAudit still consumes V4, and the source pipeline
still stops at `UsageLinearityAuditUnavailable`. No V5 publication,
EffectAudit predecessor migration, UsageLinearity pass, target phase, LIR
phase, or backend phase was added or reopened.

## Changed paths

- `src/compiler/callable_materialization/usage_linearity_handoff_v5.rs`
- `src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_origin.rs`
- `src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet.rs`

The implementation is isolated below the existing `cfg(test)` private V5
handoff module. The production callable-materialization boundary and its V4
output type are unchanged.

## Derived authority

The derivation consumes sealed I2B-A origin replay and I2B-B subject
requirements. It creates arm-free, path-qualified protocol-use sites for
ordinary indirect calls and Option/Vector traversal callbacks. A closed use
derives a distinct use-declaration producer and declaration; the relation then
binds that declaration to the exact semantic protocol. An open unresolved use
retains its exact site and semantic protocol but has no fabricated declaration,
candidate, or requirement.

```text
I2B-A exact origin replay
    + I2B-B origin-bound subject requirements
    + I2A owner/declaration/specialization authority
        -> arm-free protocol-use site
        -> generated use-declaration producer and declaration (closed only)
        -> exact closed/open semantic relation
        -> candidate-definition subject meets
        -> closed protocol-use meet
        -> prospective ordinary/traversal use
        -> private I2B-C root
```

Candidate contributors are resolved through exact I2B-B origin bindings,
ordered by their complete canonical requirement bytes, and checked against the
exact candidate owner and semantic protocol. Candidate-origin declarations
remain explicit provenance and cannot substitute for the separately generated
use declaration.

## Exact meet algebra

Both candidate-definition meets and closed protocol-use meets use the same
field algebra:

| Field | Exact meet rule |
| --- | --- |
| capability guarantee | logical conjunction |
| invocation multiplicity | `AtMostOnce` if any contributor requires it; otherwise `Multiple` |
| environment consumption | exact equality or `NoCommonProtocol` |
| capture lifetime | exact equality or `NoCommonProtocol` |
| logical parameter profile | exact equality or `NoCommonProtocol` |
| semantic result mode | exact equality or `NoCommonProtocol` |
| escape policy | `CallBound` if any contributor requires it; otherwise `MayEscape` |
| pre-UL disposition | canonical maximum: `PreUlWellFormed < PostUlConformanceRequired < UnsupportedInV1` |

Successful-meet validation is deliberately split into two independent
obligations:

```text
IndependentMeetValidationV1
    = ContributorSatisfactionValidation
    + CanonicalMeetExactnessValidation
```

Satisfaction proves the stored requirement is legal for every contributor.
Exactness separately recomputes the canonical conjunction, minima/equality,
escape meet, and disposition maximum without calling either construction
combiner. This rejects legal but unnecessarily restrictive underclaims at both
meet levels. Tests rebuild canonical bytes and identities before validation so
they exercise semantic exactness rather than only stale-fingerprint rejection.

## No-common normal form

Equality conflicts do not collapse to a Boolean or first error. The canonical
normal form records every mismatching field in fixed field order. Each fact
binds:

- candidate-definition or protocol-candidate meet stage;
- exact mismatching field;
- complete sorted observations;
- exact participant identity;
- lifted candidate ordinal, candidate-arm identity, and bytes at protocol
  level;
- complete domain-separated canonical bytes and stable identity.

Candidate-level `NoCommonProtocol` additionally binds the exact candidate
subject, use declaration, semantic protocol, producer, complete contributor
set, and candidate-origin declaration set. Protocol-level no-common records
retain every dense candidate arm and its exact outcome. Independent
reconstruction regenerates and compares the complete normal form.

R1 adds separate semantic exactness validators for candidate-level and
closed-use no-common outcomes. These validators do not call the construction
mismatch helpers. They independently resolve predecessor subject authority,
decide every mismatching field, reconstruct exact participants and typed
observed values, reconstruct contributor and origin-declaration membership,
validate dense lifted candidate-arm authority, and decide candidate-stage
versus protocol-stage failure. Low-level canonical encoders are shared only
after the expected semantic records have been independently derived.

Reminted tamper crucibles rebuild canonical bytes and stable identities before
validation. They reject wrong stage, field, participant, value, lifted
ordinal, lifted arm identity, candidate outcome, missing or extra contributor,
missing or extra origin declaration, omitted real mismatch, and fabricated
mismatch authority.

## Canonical identity and reconstruction

Domain-separated stable identities cover:

- protocol-use sites;
- use-declaration producers;
- use relations;
- candidate-definition subjects and requirements;
- candidate and closed-use no-common outcomes;
- mismatch facts;
- protocol usage requirements;
- open-use outcomes;
- prospective ordinary and traversal uses;
- the complete private I2B-C derivation root.

Canonical encodings use explicit tags, fixed-width little-endian fields,
length framing, and complete predecessor canonical bytes. Arena-local protocol
coordinates remain artifact-local lookup coordinates and are validated against
their stored semantic identity; they do not define stable equality. Equal
digests with unequal complete canonical bytes fail closed.

Independent reconstruction reruns the derivation in a different deterministic
order, re-resolves every local semantic coordinate, reconstructs all records
and identities, reruns successful and no-common exactness validation at both
levels, and compares the entire private root. Native I2B-C authority seals
before the terminal V4 compatibility adapter runs.

## Resource and lifecycle authority

Checked counters separately cover use sites, declaration producers, closed
declarations, relations, candidate meets, subject/declaration/candidate
memberships, candidate and closed-use no-common records, mismatch facts and
observations, protocol meets, prospective ordinary/traversal uses, open
outcomes, satisfaction work, field/disposition work, canonical bytes,
reconstruction work, and aggregate work.

R1 reconstruction metering walks every reconstructed semantic record,
membership, mismatch observation, prospective outcome, canonical comparison,
root, and final relational-validation unit. Its measured nonzero usage is
published only as private readiness data and contributes exactly once to the
aggregate counter; it does not enter semantic identity. Independent
reconstruction repeats this metering and rejects a tampered stored count.

The resource crucible derives measured usage, accepts every exact local limit,
rejects one below every nonzero local charge, checks canonical-byte and
aggregate boundaries, directly exercises checked counter overflow, and
rejects readiness tampering. A 512 KiB thread covers construction,
reconstruction, normal destruction, and a late terminal V4-adapter failure
after the native private root has been built. Failure returns no partially
published private derivation.

## Focused crucibles

Nineteen `i2b_c_` tests cover the required contract classes:

1. protocol-level exactness rejects all four legal underclaims;
2. candidate-level exactness rejects the same four underclaims;
3. declaration and requirement producer identity domains remain distinct;
4. digest collisions require complete canonical-byte equality;
5. no production, pipeline, EffectAudit, or UsageLinearity consumer exists;
6. closed traversal uses retain occurrence-local contributors;
7. closed ordinary uses separate use declarations from origin declarations;
8. open ordinary and traversal uses remain declaration-free;
9. local protocol-coordinate renumbering preserves every stable root byte;
10. native authority seals before the terminal V4 adapter;
11. every measured resource limit accepts the exact boundary and rejects one
    below it, with checked overflow and readiness-tamper coverage;
12. construction, reconstruction, destruction, and late V4-adapter failure are
    safe on a 512 KiB stack;
13. simultaneous equality mismatches are complete and canonically ordered;
14. reminted noncanonical successful candidate and protocol meets reject
    independently;
15. a real candidate-level lifetime conflict retains complete provenance,
    yields candidate no-common, propagates to closed-use no-common, and retains
    every candidate arm;
16. individually valid candidate requirements with simultaneous exact-field
    conflicts produce complete protocol-stage no-common authority;
17. a real two-candidate success exercises capability conjunction, invocation
    and escape minima, exact fields, and disposition propagation through
    `PostUlConformanceRequired` and `UnsupportedInV1`;
18. deliberate opposite V4/V5 candidate ordering succeeds independently for
    both ordinary and traversal domains;
19. reminted candidate and closed-use no-common records reject all semantic
    stage, participant, lifted-arm, membership, omission, and fabrication
    tampering through the independent validators.

Malformed predecessor authority remains a structured derivation error through
the complete 51-test private handoff module, including missing source
authority, foreign or incomplete origin membership, and ambiguous/orphan
recursive-current cases. `UnsupportedInV1` remains a valid stored semantic
disposition; it is not an error fallback.

## Validation record

| Gate | Result |
| --- | --- |
| focused I2B-C | 19 passed |
| complete private handoff module | 51 passed |
| callable materialization | 107 passed |
| `cargo test --all-targets` | 1270 library + 1 binary + 2 negative-ABI passed |
| `cargo test --all-features --lib` | 1668 passed, 1 ignored |
| default doctests | 6 passed |
| all-feature doctests | 11 passed |
| LIR golden module filter | 24 passed |
| native-JIT module filter | 67 passed |
| `cargo check --all-features` | passed; pre-existing warnings only |
| `cargo xtask spec-check manifest` | passed |
| `cargo fmt --all -- --check` | passed |

The standalone `--test lir_golden` and `--test native_jit` integration targets
are not present in this checkout. Their current suites are library modules and
passed through the exact filters
`compiler::backend_regression::lir_golden` and
`compiler::backend_regression::native_jit`.

## Explicit nonclaims and review boundary

This checkpoint does not:

- replace or publish `CallableTopology` V4;
- publish a complete `CallableTopology` V5 record;
- alter EffectAudit predecessor types or identities;
- implement UsageLinearity validation or proof publication;
- make explicit generic specialization available to production source;
- change representation, target, LIR, JIT, AOT, or runtime behavior.

Review should reject any hidden dependency on V4 candidate selection,
arena-local IDs, allocation order, target/layout facts, or post-UL authority.
The next step requires separate authorization. Production remains exactly:

```text
EffectAuditedCompilation
    -> UsageLinearityAuditUnavailable
```
