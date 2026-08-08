# MonoCat pipeline typestate v1.0

## Current implemented chain

The canonical implemented compiler boundary is:

```text
MonomorphizedMonoCatProgram
    -> EvidenceErasedMonoCatProgram
    -> SemanticallyTypedMonoCatProgram
    -> EGraphOptimizedMonoCatProgram
    -> TargetSignedMonoCatProgram
    -> LowerableMonoCatModule
    -> LirModule
    -> OwnershipValidatedLirModule
    -> BackendLegalLirModule
    -> LegalizedCompilation
    -> NativeCompilation
```

`CompilerPipeline::lower_to_lir` is the production orchestrator for that chain.
Individual consuming transitions remain public or compiler-visible where
focused pass tests and certified internal transactions need them.

## Phase contracts

| Input | Transition | Output | Established authority |
|---|---|---|---|
| `MonomorphizedMonoCatProgram` | evidence-free validation | `EvidenceErasedMonoCatProgram` | No `CatEvidenceOperation` survives |
| `EvidenceErasedMonoCatProgram` | semantic signature derivation | `SemanticallyTypedMonoCatProgram` | Concrete semantic signatures derived without fallback |
| `SemanticallyTypedMonoCatProgram` | target-bound categorical optimization | `EGraphOptimizedMonoCatProgram` | Exact target, optimizer policy, and optimization reports bound |
| `EGraphOptimizedMonoCatProgram` | target signing | `TargetSignedMonoCatProgram` | Definitions and structures are complete enough for classification |
| `TargetSignedMonoCatProgram` | representation classification | `LowerableMonoCatModule` | Immutable target-specific representations, ABI, closure, and ownership plans |
| `LowerableMonoCatModule` | consuming SSA lowering transaction | `LirModule` | Physical instructions and lowering-finalized hidden-environment storage |
| `LirModule` | complete consuming logical validation | `OwnershipValidatedLirModule` | Structural, SSA, ABI, ownership, CFG, normal cleanup, and exceptional cleanup authority plus the exact immutable ownership report |
| `OwnershipValidatedLirModule` | consuming storage legalization and cleanup validation | `BackendLegalLirModule` | Backend-neutral storage legality, explicit origins, ordered cleanup dispositions, collision-free status identities, and preserved terminal policy |
| `ValidatedCompilation` | consuming canonical legalization | `LegalizedCompilation` | Exact backend-legal artifact, optimizer reports, target, logical ownership report, and backend cleanup report remain one transaction |
| `BackendLegalLirModule` | Cranelift emission plus independent structural native validation | private `JitArtifact` payload with `NativeCleanupEmissionReport` | Exact generated native CFG, cleanup-pad/action, status, recursion, import-ABI, and fatal-terminal structure |
| `LegalizedCompilation` | ordinary unobserved JIT compilation plus final authority validation | `NativeCompilation` | Exact JIT artifact, selected target, all three proof reports, and optimizer reports remain one transaction |

Evidence-free validation proves absence; `EvidenceErasure::run` is the separate
rewriting pass for artifacts that still contain resolvable static evidence.

## Session and target authority

`CompilationSession` stores only an exact `SelectedTarget` and one
`CategoricalEGraphConfig`. `CompilerPipeline` borrows that immutable policy.
Each compilation owns all graph and analysis state independently.

Use:

```text
CompilationSession::host_default
    compatibility entrypoint; selects the host once

CompilationSession::for_target
    exact target with default optimizer configuration

CompilationSession::new
    exact target and exact optimizer configuration
```

`CompilerPipeline::lower_to_lir` never selects the host implicitly. The target
enters at optimization and is inherited by every later transition.

## LoweredCompilation, ValidatedCompilation, and LegalizedCompilation

The canonical result owns generated `LirModule` and the exact categorical
optimization reports from the same transaction. Its surface is immutable:

```text
lir()
optimization_reports()
selected_target()
into_lir()
```

`into_lir` is a compatibility operation and discards the separately retained
reports. The explicit proof transition is:

```text
LoweredCompilation
    -- validate_lir -->
ValidatedCompilation
```

`ValidatedCompilation` retains the exact optimization reports and selected
target from the same lowering transaction. It exposes only shared LIR/proof
inspection and one `into_validated_lir` compatibility operation, which
intentionally discards the separately retained optimization reports without
stripping the LIR proof back to raw state.

The next canonical consuming transition is:

```text
ValidatedCompilation
    -- legalize -->
LegalizedCompilation
```

`legalize` accepts no target argument. It inherits the exact `SelectedTarget`
from `OwnershipValidatedLirModule`, moves that sealed module into
`legalize_storage`, and performs an exact final target-identity check before
publishing the result. It neither clones the validated LIR nor reconstructs
optimizer reports.

`LegalizedCompilation` privately owns:

```text
BackendLegalLirModule
exact EGraphOptimizationReports
```

The sealed backend artifact itself retains the exact selected target, logical
`OwnershipValidationReport`, and `BackendCleanupValidationReport`; the wrapper
does not duplicate or detach either report. Its public surface is immutable and
backend-neutral. It proves no JIT execution. AOT remains an intended but
currently unsupported backend.

`CompilerPipeline::compile_to_backend_legal` is the canonical convenience
composition:

```text
lower_to_lir
    -> validate_lir
    -> legalize
```

Each transition remains independently usable and structured errors preserve
the exact `MonoCatToLir`, `LirValidation`, `StorageLegalization`, or
`FinalTargetVerification` stage.

The final currently implemented production transition is:

```text
LegalizedCompilation
    -- compile_jit(self) -->
NativeCompilation
```

`NativeCompilation` privately owns the `JitArtifact` and exact optimizer
reports. The artifact itself retains the exact selected target, logical
ownership report, backend cleanup report, and native cleanup-emission report.
The transition performs ordinary unobserved compilation and final exact target
and authority checks. Recoverable observed-execution proofs remain
invocation-local; fatal proofs remain child-process evidence.

`CompilerPipeline::compile_jit` composes `compile_to_backend_legal` and this
consuming transition exactly once.

## Production entrypoints

```text
Linker::link_unclassified
    source/import/binding/elaboration/monomorphization only

Linker::link_compilation
    link_unclassified + CompilerPipeline::lower_to_lir

CompilerPipeline::compile_to_backend_legal
    canonical backend-neutral lower + validate + legalize composition

CompilerPipeline::compile_jit
    canonical backend-neutral composition + ordinary unobserved native JIT

Linker::link
    host-default compatibility returning LIR

Linker::link_for_target
    exact-target compatibility returning LIR

layout_translator::translate
    legacy host-default raw MonoCat compatibility wrapper
```

Phase-local fixtures may invoke individual transitions directly. Certified
optimizer candidate costing uses its dedicated transaction and must not recurse
through the ordinary pipeline.

## Explicitly absent proof states

The current chain does not claim completion of:

```text
callable materialization
effect auditing
usage or duplication auditing
linearity auditing
complete node-signature redesign
```

Those names must not become typestates until executable passes establish and
validate their invariants.

## Downstream boundaries

`LirModule` is not a backend-legal proof state. P7A makes instruction
ownership and target-bearing CFG-edge checks exact. P7B.1 additionally requires
entry-rooted block reachability, same-block definition-before-use ordering, and
cross-block SSA dominance, including predecessor-site validation of edge
arguments. P7B.2A requires exact function-entry, static-call, indirect-call,
function-reference, and return contracts, including exact `LirType` and
`RepresentationId` slots plus unique indirect callable-protocol authority.
P7B.2B additionally requires exact entry/call/return ownership conventions,
transactional consumed-argument transfer, ultimate-root alias checks, exact
call-result atom publication, borrowed-result lineage/region preservation, and
proven static-lifetime metadata. P7B.2B-R resolves parameter-selected actual
authority as either immortal or lexical, requires exact call-result regions,
requires returned lexical regions to be the entry region or a checked
descendant, and enforces bundle-aware Produced-token uniqueness.
P7B.2C1 additionally reconstructs exact semantic CFG edges, keeps parallel
successors distinct, keys ownership-phi inputs by `CfgEdgeId`, and requires the
stored ownership-edge plans to match the derived action lists exactly. This is
an exact local edge/phi contract. P7B.2C2A then establishes the global
atom-liveness fixed point: entry authority comes only from consumed ABI
parameters, instruction transitions are transactional, borrowed uses require
live roots, edges normalize exact atom identities and acquisition order, loops
converge without widening, and successful returns leave no owned obligation.
P7B.2C2B1 extends that fixed point with a private heterogeneous cleanup frame,
reverse acquisition-order action derivation, atomic ownership/resource
replacement, explicit stack-environment lifetime ends, exact normal-path
join/loop cleanup equality, referenced cleanup-plan comparison, and empty
successful returns. P7B.2C2B2 then derives exact recoverable failure snapshots
at explicit atomicity boundaries, removes consumed call arguments before
failure cleanup, publishes no failed-call results, assigns explicit policy to
every exceptional terminal, and returns an immutable compiler-private
ownership validation report. Logical ownership validation does not depend on
backend cleanup bindings.

`OwnershipValidatedLirModule` is now the consuming, sealed result of all
logical validation listed below. Its `LirModule` and
`OwnershipValidationReport` cannot be separated or mutated:

```text
structural and checked-ID validation
entry-rooted reachability, ordering, and SSA dominance validation
exact call and return shape validation
exact entry, call, and return ownership validation
exact CFG ownership-edge and ownership-phi validation
canonical atom-liveness frame and loop convergence validation
exact normal-path cleanup-plan convergence validation
exact recoverable-failure and exceptional-terminal cleanup validation
```

P7B.2A proves shape, while P7B.2B plus P7B.2B-R prove the currently supported
interprocedural ownership meaning. P7B.2C1, P7B.2C2A, P7B.2C2B1, and
P7B.2C2B2 prove exact semantic edge authority, canonical atom-liveness,
normal-path cleanup convergence, and exact logical exceptional cleanup
authority. P7C seals the unchanged logical module together with that exact
report. P8A.1 records logical-to-backend expansions and terminal origins,
binds ordered cleanup actions to exact backend-neutral resources, centralizes
collision-free status identities, and seals both reports inside
`BackendLegalLirModule`.

P8A.2A now proves Cranelift cleanup-pad realization, status propagation,
runtime-import ABI declaration structure, recursion balance structure, and
fatal invalid-sum structure before a general JIT function is defined. Its
entity-based witness and immutable compiler-private report remain downstream of
the AOT-neutral `BackendLegalLirModule`.

P8A.2B1 additionally provides an optional compiler-private, invocation-local
recoverable-execution proof. Observed Cranelift functions use a preallocated
non-unwinding trace sink; a safe `Prepared -> Executed -> Finalized` session
replays status, recursion, cleanup action ordering, runtime/proof-only
dispositions, and the final runtime ledger against the sealed native-emission
report. Ordinary JIT compilation remains unobserved and uses the same ABI and
semantic artifact.

P8A.2B2A removes the temporary artifact/runtime active-observer slot. Every
native call now owns an explicit `NativeInvocationContext`; recursion and
optional observer authority are resolved only through that stable pointer.
Barrier-synchronized stress tests prove observed/observed and
observed/unobserved isolation for independently compiled artifacts and
independent runtime ownership domains. `JitArtifact` remains deliberately
`!Send + !Sync`, so same-artifact reentrancy and shared mutable runtime domains
are not claimed.

P8A.2B2B now proves actual process-fatal invalid-sum execution in child
processes. The production callback receives exact layout/tag authority once and
aborts without status or result publication. An ABI-identical private returning
stub is stopped by the immediately following defensive machine trap. The proof
uses invocation-local fixed evidence and remains separate from recoverable
`LOOMNCTR` observation.

P2B.3A now provides the canonical backend-neutral result without collapsing
authority:

```text
LegalizedCompilation:
    BackendLegalLirModule
    optimization reports
    exact selected target
    logical ownership report
    backend cleanup report

NativeCompilation:
    JitArtifact
    exact selected target
    optimization reports
    logical ownership report (artifact-retained)
    backend cleanup report (artifact-retained)
    native cleanup-emission report (artifact-retained)
```

P2B.3B implements `NativeCompilation` without raw decomposition or
independently replaceable proof reports. It stores no invocation outcome,
recoverable-execution proof, fatal evidence, or observer state.

AOT object emission is an explicit `HistoricalRecoveryRequired` operation that
accepts backend-legal authority, emits no output, and performs no JIT fallback.
A future implementation requires a separate recovered backend and proof chain.
Same-artifact JIT reentrancy and shared mutable runtime-domain concurrency
remain unclaimed.
