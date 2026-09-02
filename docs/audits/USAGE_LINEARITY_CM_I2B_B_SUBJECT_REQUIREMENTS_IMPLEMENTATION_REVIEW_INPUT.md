# UL-CM-I2B-B Implementation Review Input

Status: bounded private implementation complete; stop for adversarial review
before candidate-definition meets, protocol meets, or any production cutover.

## Authority and scope

| Item | Authority |
| --- | --- |
| Entry tag | `loom-v0.3.2-ul-cm-i2b-a` |
| Entry commit | `4f4e7ecb05f789ae1b940c1878e48f1843ce8df2` |
| I2B-B implementation | `faa7b1b` |
| I2B-B declaration-role verification | `7439d04` |
| Toolchain | `stable-x86_64-pc-windows-msvc` |
| Target directory | `C:\\Users\\gregg\\Loom-target-compiler-msvc` |
| Build jobs | `2` |

I2B-B is private test-only shadow derivation. Production still publishes
`CallableTopology` V4, EffectAudit consumes V4, and the source pipeline stops at
`UsageLinearityAuditUnavailable`. No V5 publication, candidate/protocol meet,
EffectAudit migration, UsageLinearity pass, target phase, or backend phase was
added.

## Changed paths

- `src/compiler/callable_materialization/usage_linearity_handoff_v5.rs`
- `src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_origin.rs`
- `src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_subject_requirement.rs`
- `src/pcg/callable_topology.rs` (`cfg(test)` verification helpers only)
- `docs/compiler/USAGE_LINEARITY_CM_HANDOFF_IMPLEMENTATION.md`
- `docs/compiler/USAGE_LINEARITY_CM_I2B_B_SUBJECT_REQUIREMENTS.md`
- `docs/audits/USAGE_LINEARITY_CM_I2B_B_SUBJECT_REQUIREMENTS_REVIEW_INPUT.md`

## Implemented authority

The private replay now derives ordinary indirect `CatEval` provenance at each
structural occurrence from the closure child's sealed origin-flow tree. V4
candidate sets are checked only by the terminal compatibility adapter and
cannot mint provenance. Shared graph nodes retain distinct path-qualified
occurrences; an open closure remains open even if a fabricated V4 candidate set
could name a definition.

Every exact supported subject origin produces one separately retained
requirement:

```text
DirectDefinition
StaticDefinitionReference
CurryConstruction
UncurryConstruction
FixConstruction
CurrentClosureReference
TraversalProtocolProjection
```

Candidate requirements bind the exact subject and producer rule, stable
protocol declaration, semantic protocol, source-aware parameter profile,
semantic result mode, construction-local capture contract, recursive-current
authority where applicable, invocation/environment/capability/lifetime/escape
fields, and cross-field disposition. CurrentClosure binds its exact occurrence
and inherited recursive construction rather than minting a new origin kind.
Multiple origins remain multiple requirements.

## Declaration multiplicity and use-role correction

The implementation does not treat a local protocol coordinate as a unique
declaration key. One local signature may support distinct exact construction
declarations. Ordinary invocations retain the complete sorted, deduplicated
candidate-origin declaration set proved by their exact origins. That plural
set is provenance only. It does not select or manufacture the singular
protocol-use declaration: closed calls retain
`PendingClosedMeetDeclaration`, while open calls retain
`OpenAdmissionRequired`. Subject requirements bind declarations through exact
origins. Full declaration bytes, not local IDs or fingerprints, are
authoritative.

`TraversalProtocolProjection` remains a separate declaration-bound reference
record. It is not a candidate requirement or meet and mints no
invocation/environment/capability/lifetime fields. Complete but unsupported V1
requirement combinations are retained as `UnsupportedInV1`; malformed,
missing, foreign, or contradictory authority returns a structured error and
publishes no record.

## Mandatory declaration-role and order gate

The bounded verification commit proves:

1. one local protocol and two exact Curry construction origins retain two
   distinct stable declaration identities and two exact origin-bound
   requirements with otherwise equal semantic requirement fields;
2. the ordinary invocation's candidate declaration set is exactly those two
   declarations while its singular use state is
   `PendingClosedMeetDeclaration`;
3. duplicate, dropped, and cross-substituted declaration/requirement bindings
   fail independent reconstruction;
4. content-only declaration lookup rejects the plural case as ambiguous;
5. local protocol-ID renumbering preserves complete native V5 replay,
   requirement, and root bytes;
6. deliberately opposite V4/V5 candidate orders are accepted because each is
   independently canonical; V5 seals before V4 comparison;
7. mutating only V4 leaves native V5 bytes unchanged but fails the terminal
   adapter, while mutating V5 fails independent reconstruction;
8. the bridge uses exact definition/I2A-owner authority rather than ordinal
   equality across identity domains.

## Canonical and lifecycle authority

New domain-separated identities cover ordinary origin invocation/replay,
requirement subject, candidate subject requirement, traversal projection, and
the complete private derivation root. Canonical encodings use explicit tags,
fixed-width little-endian fields, length framing, and complete predecessor
identity bytes. Equal digests with unequal canonical bytes reject.

Independent reconstruction reruns ordinary replay and subject derivation in a
different deterministic order and compares every record, payload, identity,
binding, projection, and root. Checked counters cover occurrences, origin
memberships, requirements, bindings, projections, cross-field work, canonical
bytes, and aggregate work. Exact-limit, one-over, overflow, 512 KiB success,
late-failure, and atomic nonpublication paths are exercised.

## Focused crucibles

Ten `i2b_b_` tests prove:

1. exact construction provenance for one ordinary closed indirect call;
2. occurrence-local identities for a shared ordinary call node;
3. no provenance invention for an open ordinary call;
4. one requirement per origin without subject selection or union;
5. exhaustive rule coverage across direct, static, Curry, Uncurry, Fix,
   CurrentClosure, and traversal projection subjects;
6. field, record, and root tamper rejection;
7. allocation/worklist perturbation stability;
8. exact resource limits plus 512 KiB success and late failure;
9. the declaration-role and independent V4/V5 ordering gate above;
10. no production, EffectAudit, pipeline, LIR, or backend consumer.

The complete private handoff module has 32 passing tests. The broader callable
materialization surface has 88 passing tests.

## Validation record

| Gate | Result |
| --- | --- |
| focused I2B-B | 10 passed |
| complete private handoff module | 32 passed |
| callable materialization | 88 passed |
| `cargo test --all-targets` | 1251 library + 1 binary + 2 negative-ABI passed |
| `cargo test --all-features --lib` | 1649 passed, 1 ignored |
| default doctests | 6 passed |
| all-feature doctests | 11 passed |
| LIR golden module filter | 24 passed |
| native-JIT module filter | 67 passed |
| `cargo check --all-features` | passed; pre-existing warnings only |
| `cargo xtask spec-check manifest` | passed |
| `cargo fmt --all -- --check` | passed |
| `git diff --check` | passed |

The old standalone `--test lir_golden` command is not present in this checkout;
Cargo exposes only the `negative_abi` integration target. The same 24 goldens
are current library tests and passed through the exact module-qualified filter
`compiler::backend_regression::lir_golden`. Native JIT similarly passed through
`compiler::backend_regression::native_jit`.

## Review boundary

Review should reject any hidden dependency on V4 candidates, arena-local IDs,
helper-definition equality, physical layout, target facts, or post-UL
capability. The next authorized work, if separately accepted, is a private
candidate-definition/protocol meet derivation. Production V5 publication and
EffectAudit predecessor migration remain deferred and must later cut over
atomically.
