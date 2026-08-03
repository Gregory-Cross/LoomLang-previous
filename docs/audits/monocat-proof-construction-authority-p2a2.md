# MonoCat proof-construction authority (P2A.2)

## Scope and entry state

P2A.2 begins at `c05c726611a92966b4a29f53d56b7a71025a54b0`
(`Validate semantic fixture and optimizer target authority`). It seals the
construction, mutation, and extraction authority of the five implemented
MonoCat typestates. It does not consolidate the compiler driver, make
`LowerableMonoCatModule` immutable, or introduce future semantic phases.

The pre-existing unstaged `src/lib.rs` edit remains outside this checkpoint and
has SHA-256
`466925C19CB301BE2A70111637B610D4A633D2816C5498A54472EDEE9E70A00C`.

## Previous authority inventory

Before this checkpoint, `MonoCatArtifact::new` and the macro-generated phase
wrappers exposed crate-wide generic authority:

| Previous operation | Previous effect | P2A.2 disposition |
|---|---|---|
| `MonoCatArtifact::new` | Package arbitrary module/structure pairs | Private to the paired payload implementation |
| `module_mut` | Mutate a validated artifact in place | Removed |
| `parts_mut` | Mutate both halves of a validated artifact | Removed |
| `into_parts` | Separate the paired authority | Removed |
| `from_artifact` | Mint any macro-generated phase from raw payload | Removed |
| `into_artifact` | Strip any macro-generated phase proof | Removed |
| optimized `from_parts` | Attach arbitrary target and reports to raw payload | Removed |
| `into_signing_parts` | Extract optimized payload without signing authority | Removed |
| signed `into_parts` | Separate a signed payload before classification | Replaced by a private classification-only consumption path |

The sole intentionally general raw boundary remains
`MonomorphizedMonoCatProgram::from_parts`. It establishes only the earliest
monomorphized state and no evidence, semantic-signature, target, optimizer, or
representation proof.

## Sealing design

P2A.2 uses pass-specific, non-cloneable access and completion capabilities.
Their fields are private, they implement neither `Default` nor deserialization,
and their constructors are private to the pass that performs the work. The
paired payload accepts a transition only with the exact capability for that
transition. Capabilities never appear in public results.

The implemented chain is:

```text
MonomorphizedMonoCatProgram
    -- EvidencePassAccess + validation/rewrite certificate -->
EvidenceErasedMonoCatProgram
    -- SemanticPassAccess + derivation/existing-validation certificate -->
SemanticallyTypedMonoCatProgram
    -- OptimizationPassAccess + completion certificate -->
EGraphOptimizedMonoCatProgram
    -- TargetSigningAccess + shared signing validation -->
TargetSignedMonoCatProgram
    -- private ClassificationPayloadAccess -->
LowerableMonoCatModule
```

An error path drops its owned working payload and cannot produce a completion
capability or successor state.

## Evidence construction authority

`EvidenceErasedMonoCatProgram::validate` opens the monomorphized payload only
with `EvidencePassAccess`, checks the complete graph for surviving
`CatEvidenceOperation`, and publishes with `EvidenceValidationCertificate`.

`EvidenceErasure::run` uses the same pass access, performs its rewrite in an
owned transaction, discards static parameter/capture tables, independently
rechecks that no evidence operation survives, and publishes with the distinct
`EvidenceRewriteCertificate`. Neither path performs semantic derivation.

## Semantic construction authority

`semantic_signature::derive` consumes the evidence-free state with
`SemanticPassAccess`, derives and materializes signatures in a local owned
transaction, and publishes only with `SemanticDerivationCertificate`.

`semantic_signature::validate_existing` consumes through the same restricted
pass access but publishes with the separate
`ExistingSemanticValidationCertificate` only after every P2A.1 validation
succeeds. The P2A.1 exhaustive node policy and callable/table checks are
unchanged. Its `NoNodeSignatureRequired` disposition continues to mean
"sufficient for current downstream consumers," not that a node lacks a
mathematical domain or codomain.

## Optimizer and target authority

Enabled and disabled optimization are the only constructors of
`EGraphOptimizedMonoCatProgram`. Both consume the typed payload with
`OptimizationPassAccess`; the final paired artifact requires
`OptimizationCompletionCertificate`. The exact `SelectedTarget` and reports
are created and attached inside the optimizer boundary.

Signing receives an opaque `TargetSigningInput` through
`TargetSigningAccess`. The caller cannot supply a replacement target. One
shared signing validator checks definition signatures, referenced structures,
and preliminary closure planning before either production signing or internal
candidate classification.

`TargetSignedMonoCatProgram` has no raw constructor and exposes only read-only
inspection. Its payload is consumed for representation classification by a
private method and a private classification access capability.

## Certified optimizer candidates

Physical candidate costing no longer constructs an
`EGraphOptimizedMonoCatProgram` with synthetic final reports and no longer
constructs a `TargetSignedMonoCatProgram`. It creates the compiler-private
`CertifiedOptimizerCandidate` only inside `categorical_egraph`, after receiving
a validated categorical candidate/original region and constructing a detached
candidate module.

The candidate carries the exact selected target, paired artifact, and an
explicit internal `CandidatePlanning` report disposition. A dedicated
`RepresentationClassifier::classify_optimizer_candidate` boundary performs
the same signing validation used by production, then runs the shared
classification implementation. The candidate and its lowerable result remain
inside transactional cost planning; failures cannot mutate the live optimized
module.

Production `RepresentationClassifier::classify` continues to accept only
`TargetSignedMonoCatProgram`.

## Architecture guards

A focused source-architecture test inspects the three owning modules and fails
if the generic constructor/mutation/extraction names return, if optimized raw
`from_parts` construction returns, or if token-free signing extraction is
restored. Rust privacy additionally prevents external callers from naming the
paired artifact, constructing completion capabilities, populating optimized or
signed struct literals, or invoking raw representation classification.

Positive evidence, semantic derivation, existing-fixture validation, enabled
and disabled optimization, signing, classification, candidate transaction, LIR
golden, and native-path tests exercise the permitted transitions.

## Deferred work

P2B remains responsible for driver consolidation and classified-artifact
immutability. P2A.2 deliberately leaves `LowerableMonoCatModule` fields and the
current source-to-LIR driver sequence unchanged.

**Later history:** P2B.1 subsequently made every classified-artifact field
private and moved SSA's hidden-environment feedback mutation into an opaque,
consumed lowering transaction. See
`docs/audits/classified-monocat-immutability-p2b1.md`. Driver consolidation
remains deferred to P2B.2.

## Validation

The final matrix used
`CARGO_TARGET_DIR=C:\Users\gregg\Loom-target-compiler-msvc` and
`CARGO_BUILD_JOBS=2`.

| Command | Result |
|---|---|
| `cargo test --lib -j 2` | Passed: 212 tests |
| `cargo test --test characterization -j 2` | Passed: 5 tests |
| `cargo test --test lir_golden -j 2 -- --test-threads=1` | Passed: 24 tests |
| `cargo test --test native_jit -j 2 -- --test-threads=1` | Passed: 64 tests |
| `cargo test --test negative_abi -j 2` | Passed: 2 tests |
| `cargo test --all-targets -j 2` | Passed |
| `cargo test --features categorical-egraph-pilot -j 2` | Passed: library 262, golden 24, native JIT 65, all integration tests and doctests |
| `cargo test --features heap-vector-pilot -j 2` | Passed: library 446, golden 24, native JIT 65, all integration tests and doctests |
| `cargo test --all-features -j 2` | Passed: library 606, golden 24, native JIT 66, all integration tests and doctests |
| `cargo xtask spec-check manifest` | Passed |
| `cargo fmt --all -- --check` | Passed |
| `git diff --check` | Passed |

The matrix retains only the repository's pre-existing warnings. No LIR
snapshots were updated.
