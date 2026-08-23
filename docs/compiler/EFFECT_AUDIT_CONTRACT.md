# Effect Audit Contract

Status: Wave 1 implementation contract derived from Loom target v0.3.2 and roadmap v0.2.2.

## Boundary

The complete `EffectAudit` consumes `CallableMaterializedMonoCatProgram` and
atomically publishes sealed `EffectAuditedMonoCatProgram`. Its implementation
is divided into checkpoints: EA-1 derives exhaustive context-free local facts;
EA-2 builds exact occurrence-sensitive structural expressions with unresolved
call authority; EA-3 resolves calls, traversal callbacks, loops, and recursive
SCC summaries; EA-4 validates completeness, canonicalizes the result, and alone
publishes the sealed artifact. Later phases consume that final authority; they
do not recompute purity, failure, or resource behavior ad hoc.

## Three independent authorities

```text
SemanticEffectSignature = finite symbolic EffectExpr

EffectExpr =
    Empty
  | Event(EffectIdentity)
  | Seq(EffectExpr, EffectExpr)
  | Choice(EffectExpr, EffectExpr)
  | Repeat(EffectExpr)
  | RecursiveScc(SccIdentity, EffectExpr)
  | UnknownOrdered

FailureAndTotalitySignature {
    totality: ProvenTotal
            | TotalUnderPrecondition(PropositionIdentity)
            | StatusPartial(FailureSignatureIdentity)
            | GeneralRecursive
            | Unknown
    ordered recoverable failure cases
}

ResourceObservationSummary {
    ordered allocation/failure observations
    publication and rollback boundaries
    resource-limit exposure
    observable finalizer/external lifetime behavior
    allocation-neutrality and destruction-order facts
}
```

Failure and resource authorities likewise use finite symbolic ordered summaries
for choice, repetition, and recursive SCCs rather than pretending to contain a
literal unbounded runtime trace. Straight-line summaries retain exact order.

These records remain separately addressable and fingerprinted. A combined
comparison is allowed; a vague `pure` bit or numeric score is not authoritative.

Ordinary retain/release timing and compiler cleanup bookkeeping are not semantic
effects. Checked arithmetic failure belongs to failure/totality. Recoverable
allocation failure appears in both failure/totality and resource observation:
the former records the status-partial program result, while the latter records
the observable allocation attempt and failure point. Lifetime behavior remains
resource observation.

## First-profile primitive facts

The audit consumes `CheckedDefaultExplicitIntegerFamiliesV2` identities.
Checked arithmetic is `StatusPartial`; wrapping arithmetic is total; saturating
arithmetic has its own total semantics. Division/remainder and shifts retain
their exact ordered failure cases. No wrapping algebraic evidence may authorize
checked arithmetic.

I/O primitives produce ordered semantic effects. Allocation normally has no
semantic effect but records resource observation and observable failure.
Fatal representation violations are witnessed fatal terminals, not recoverable
failure cases.

## Derivation

The audit visits reachable structural occurrences and call edges
deterministically. A graph node shared by two execution positions produces two
operational occurrences. Sequential composition concatenates ordered
observations. Branches preserve decision regions and join compatible summaries
without leaking branch-local facts. Loops and recursive SCCs use a monotone
finite symbolic summary calculation; unresolved termination remains
`GeneralRecursive` or `Unknown`, never `ProvenTotal` by default.

Recoverable failures and termination remain independent. In the current
representation, `GeneralRecursive` may coexist with nonempty ordered failure
cases; neither fact erases the other.

EA-3A stores resolved expressions in an immutable typed arena. A definition
summary is computed once; each call carries a distinct occurrence-derived
invocation region and references the shared summary. Closed indirect candidates
remain candidate-specific dispatch arms. Open protocols consume a separate
EffectAudit operational bound or produce a maximal unknown result. Missing
bounds never imply purity or termination.

EA-3 consumes W1-CM SCC membership and validates it; it does not rebuild a
competing call graph. W1-CM-T must recover occurrence-sensitive traversal
candidate sets and add their concrete call edges before that membership is
frozen. EA-3B V2 canonicalizes the resulting structural SCC authority, binds
it to the complete W1-CM V4 topology bytes, and preserves the exact OptionMap
or VectorMap kind on every closed traversal edge. EA-3C
then consumes the published callee-first order and builds finite recursive
member equations with explicit member-entry projections, direct external and
protocol dependency manifests, and a finite may-failure index for every
completed definition. Concrete invocations consume that target index, including
through acyclic wrappers; they never treat a shallow recursive marker as exact
may-failure authority. The equation
arena remains exact ordered authority; the failure index does not replace it.
Traversal/Iterate resolution and endpoint reachability land in their dedicated
EA-3 checkpoints before EA-4 publication. EA-3D consumes W1-CM-T candidates and
regenerated EA-3B SCCs; it never infers callback targets or patches SCCs.
Its preceding EffectAudit preparation boundary creates an artifact-bound
builder from the exact materialized artifact and binds each operational bound's
local protocol ID, caller-supplied originating complete canonical protocol
identity, and maximum at insertion after complete-byte comparison with the
artifact. A bare local ID or prebuilt raw bounds table is not production or
cross-artifact authority.

Direct and recursive calls use the target definition summary. Closed indirect
calls use a conservative join over candidates. Open indirect protocols must
carry declared conservative effect/failure/resource bounds and every admitted
candidate must conform.

Strict evaluation, failure, publication, cleanup, and I/O order is preserved.
Hidden-environment observations are recorded without exposing physical layout.

## Reference-oracle exhaustion

Interpreter step and call-depth ceilings are oracle controls, not Loom program
failure cases. `InterpreterStepLimitExceeded` and
`InterpreterCallDepthLimitExceeded` mean the oracle declined to continue. They
must never enter `FailureAndTotalitySignature`, `LoomStatus`, optimizer semantic
facts, or native differential expected results unless a future language profile
separately specifies execution limits.

## Refinement authority

Only a witnessed proposition/test operation creates branch refinement. An
ordinary `Bool` result creates no proposition. Refinements are bound to exact
decision regions and immutable value identities and cannot escape to siblings or
parents.

## Required diagnostics and tests

Reject pure claims over I/O/mutation, total claims over checked operations,
reordered failures or I/O, allocation-neutral claims over allocation,
retain/release promoted to effects without profile authority, illegal joins,
ordinary Boolean proposition fabrication, candidate-contract mismatch, and
interpreter-limit contamination.

Crucibles include pure scalar calls, checked failure, allocation, ordered
effectful fanout, branch-local refinement, recursive unknown totality, and
indirect-call conservative summaries.

## Exit gate

Every reachable definition and executable node has exact, independently
reconstructible effect, failure/totality, and resource records. Reports are
deterministic and no physical representation choice has occurred.
