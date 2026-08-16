# Certified Optimizer Phase Contract

Status: Wave 1 implementation contract derived from Loom target v0.3.2 and roadmap v0.2.2.

## Phase order

```text
UsageAuditedMonoCatProgram
  -> TargetSigning
TargetSignedMonoCatProgram
  -> MainCertifiedOptimizer
CertifiedOptimizedMonoCatProgram
  -> RepresentationClassifier
```

Target signing binds exactly once:

```text
SelectedTarget identity
NativeJitBaselineV1 RuntimeAbiIdentity
ThreadConfinedNonAtomicRcV1 ThreadingProfile
CheckedDefaultExplicitIntegerFamiliesV2 PrimitiveSemanticsId
resource-failure policy
physical-policy versions required by candidate costing
```

Layout equality never permits target substitution. Runtime descriptor callbacks
remain runtime-control edges and are not added to Loom callable topology.

## Pre-audit normalizer

Only a closed deterministic structural normalizer may run before audits. Each
change must preserve an independently computed
`OperationalSkeletonFingerprint` covering ordered executable events, branch and
decision topology, binding/capture scope, failure order, cleanup/publication
boundaries, obligation boundaries, relevant intermediate lifetimes, and visible
divergence boundaries.

For Wave 1 the closed rewrite set is intentionally tiny: identity-composition
elimination and equally transparent syntactic canonicalization only. It cannot
use algebraic models, target cost, heuristics, constant evaluation, or
purity/discardability assumptions. It cannot drop, duplicate, evaluate, or
reorder executable subterms; eliminate cases/projections/branches; or cross
failure, cleanup, publication, resource, or obligation regions.

## Main optimizer

The main bounded optimizer consumes only the exact target-signed audited
artifact. Candidate construction is transactional and deterministic under
iteration, node, growth, time, and memory budgets.

Every changed candidate declares affected callable topology, effect,
failure/totality, resource, usage, and refinement records. It either replays an
independent preservation certificate or reruns every affected audit. Unchanged
summaries cannot be inherited by assertion.

The initial Wave-1 optimizer profile may not change callable constructions,
call edges, protocols, captures, or recursion SCCs. Callable topology is an
invariant of every candidate. A future topology-changing profile must rerun
CallableMaterialization before EffectAudit and UsageLinearityAudit.

Branch-local assumptions live in separate structural regions. Certificates bind
to region identity, immutable values, invalidating effects, and refinement
context fingerprint. No equality or proposition unions into a sibling or parent
region.

Target-bound costing may invoke the real representation/ownership planner on a
private candidate clone. Trial artifacts never mint a production phase proof.
Only the selected validated candidate becomes `CertifiedOptimizedMonoCatProgram`.

## Reconnection

Representation classification consumes only certified optimized authority.
Ownership elaboration derives physical actions and
`LoopBackedgeOwnershipPlan` from target-independent usage plans. It cannot
weaken semantic obligations or rediscover callable topology.

The canonical LIR validator stack remains singular. An interpreter accepts raw
LIR only by invoking that stack, or accepts an already validated authority; it
must not maintain a parallel definition of valid logical LIR. Negative tests
retain rejection of malformed CFG/SSA, ownership provenance, target,
RuntimeAbiIdentity, and PrimitiveSemanticsId.

## Required diagnostics and tests

Reject pre-audit executable-subterm changes, wrong phase entry, wrong target or
runtime/primitive identity, stale audit reports, incomplete affected-record
sets, invalid certificates, branch-refinement escape, and trial proof-state
publication.

Crucibles include pure accepted rewrites, checked/status-bearing dropped-subterm
rejection, branch-region isolation, candidate audit rerun, equal-layout distinct
target rejection, deterministic disabled pass-through, and unchanged
interpreter/JIT results plus normalized resource traces.

## Exit gate

The optimizer runs after all semantic audits and exact target signing; every
selected change has current audit authority; classification consumes only that
result; and no pre-audit transformation can alter the operational skeleton.
