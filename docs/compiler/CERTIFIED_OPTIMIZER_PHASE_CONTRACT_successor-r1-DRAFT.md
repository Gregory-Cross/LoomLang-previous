# Certified Optimizer Phase Contract

Status: Wave 1 implementation contract derived from Loom target v0.3.2 and roadmap v0.2.2. Successor revision r1 (**DRAFT, NOT INSTALLED**) adds the target-signing association, the checked retained-original alternative and the transition/rejection matrix from TARGET-PIPE-010, -011 and -018 of target v0.5.0-review.2. Clauses not changed here keep their predecessor meaning.

This is the M1 successor draft; the [integration record](drafts/target-o0-r1/README.md) records its decisions and remaining stops. The hash-bound predecessor remains
byte-identical; this document is not an in-place amendment, an installed contract,
an implementation, phase advancement, or a production reopening. Every successor
test and seal described here is **NOT RUN**. No passing evidence is asserted.

D-G2a(i) selects verification of audit-consumed policy components, and D-G2b I-1
uses one target-free recording handle as specified below. M1 preserves the base.
D-F12e remains deferred: the production cutoff and its existing seal remain
unchanged until a separate owner-authorized reopening. G7, record schema and
policy values, record placement alternatives, physical-version identity,
regression-route design, identity minting, and the other R1 decisions remain
pending except for these expressly selected choices. This draft changes no
typestate predecessor document or language semantics.

## Phase order

```text
UsageAuditedMonoCatProgram
  -> TargetSigning
TargetSignedMonoCatProgram
  -> checked optimization boundary
       O0:     OriginalRetained (consumes the signed input; no search)
       search: MainCertifiedOptimizer (W1-OPT only)
CertifiedOptimizedMonoCatProgram   (sealed disposition: OriginalRetained | Transformed)
  -> RepresentationClassifier
```

## Target-signing association

Target signing consumes exactly one sealed `UsageAuditedMonoCatProgram` and the
compilation's immutable `CompilationSession`. It validates and binds exactly once.
It does not plan, optimize, classify or introduce semantic policy. It publishes one
`TargetSignedMonoCatProgram` or fails without a successor, leaving its input unchanged.

| Association | Issuer | Signing check | Retained owner |
|---|---|---|---|
| Audited subject and `UsageAuditedProgramIdentity` | UsageLinearityAudit | Sealed audit output only; the identity recomputes from complete canonical bytes | Signed artifact, by move |
| Retained EffectAudit identity and evidence manifest | EffectAudit finalization | Byte-equal to the EffectAudit identity bound by the audited subject | Audited subject, unchanged |
| Retained usage evidence manifest and obligation reports | UsageLinearityAudit | Present and byte-equal to the identities bound by the audited subject | Audited subject, unchanged, through classification |
| Semantic-policy components actually consumed by a relying audit: primitive semantics, resource-failure semantics, traversal contract or other policy classified as semantic, only where consumption is established | Session selection before the relying audit; the target-free recording handle captures consumption at audit time and the audited publication seals it | Every required consumed component has a recorded value. The corresponding session bytes equal the recorded bytes; a required missing component always rejects. Signing never fills a record from the session | Consumed-component record in the audited authority; reference and exactly the verified component set in the signing binding |
| Target `NativeTargetIdentity`: layout, triple, calling convention, `NativeJitBaselineV1` runtime ABI with `ThreadConfinedNonAtomicRcV1`, `CheckedDefaultExplicitIntegerFamiliesV2` primitives | Session `SelectedTarget` | Integrity; runtime and primitive identities equal the identities named in this row. Where primitive policy was consumed by an audit, the admitted primitive identity also equals its recorded policy | Signing binding; inherited unchanged downstream |
| Applicable physical-policy versions | Versioned compiler physical policy | Every version consumed by classification and later physical phases is supported; under search, also every version that candidate costing requires | Signing binding; classification verifies that it applies these versions |

**Consumed-policy rule (D-G2a(i), D-G2b I-1).** One target-free recording handle
carries the session-owned immutable semantic-policy value into the relying audits,
with no implicit default. The audit-facing policy access records the component and
its canonical value during the audit, by construction. The audit entry paths receive
this handle explicitly; it is not a `SelectedTarget` or `CompilationSession` input.
The target-independence boundary remains in force.

The audited authority attests exactly what was consumed. It does not reconstruct
the consumed set after the audit from a session, configuration, current constants,
or guessed behavior. Accessing policy without recording that access cannot yield a
valid audited publication. Required verification includes a capability-bypass seal
and a checked negative for an attempted audit read without recording it. Both are
NOT RUN here; this draft invents no passing implementation or test result.

Signing verifies the sealed consumption record and compares exactly its required
components. A required component missing from that record always rejects with
`SemanticPolicyUnrecorded`; there is no session fallback. A missing or unverified
consumption record is not a verified empty set. Unconsumed components are not added
to the verified set merely because the session carries them. This selects no new
resource-failure, traversal, evidence/rule or other semantic-policy values.

**Record-placement dependency.** Under R-a, EA-consumed components are recorded as
the proposed ninth authority on the V5 manifest after C10 makes V5 the EA producer;
the frozen V4 manifest remains untouched. No positive W1-TARGET or W1-O0 evidence
is admissible before C10 under R-a, even if a draft or test adapter can compose the
proposed entries. The genuine UL-C artifact, consumption record and remaining
signing prerequisites must also exist.

R-b is optional only where UL's own consumption of a component is proven. A checked
UL-C record that carries both EA and UL consumption, preserving the EA record's
association through the bound EA identity, is a record-placement alternative. This
draft mentions that alternative without selecting it; it permits no retrospective
recording, unaudited policy completion or pre-C10 positive under R-a. Record schemas
and placement beyond these dependencies remain pending.

Signing runs no closure, storage or layout planning. Authoritative physical planning
belongs to representation classification. Optimizer settings, budgets, timeouts,
caches, compact fingerprints and readiness counters are not signed identity. Identity
and policy comparisons use complete canonical bytes; equal digests are an index only.
Checks that depend only on the audited subject precede checks against the session, and
target admission precedes policy comparison, so each rejection has one deterministic
first error. The R1 detailed check-order proposal remains subject to its pending
decision and review; it is not an installed implementation order.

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

The main bounded optimizer runs only when the session selects search. It consumes
only the exact target-signed audited artifact. Candidate construction is
transactional and deterministic under iteration, node, growth, time, and memory
budgets. When the session selects O0, the boundary takes the retained-original
alternative and constructs no optimizer state.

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
`CertifiedOptimizedMonoCatProgram` is a sealed checked disposition with exactly two
alternatives. `Transformed` holds the selected validated candidate together with its
valid current reports and preservation evidence (TARGET-PIPE-011); no other candidate
becomes `Transformed`. `OriginalRetained` holds the consumed target-signed input
itself, as specified under Retained original (O0). No other value becomes
`CertifiedOptimizedMonoCatProgram`, including a trial artifact, a test-only regression
artifact and a pass-through rebuilt from a phase before signing.

## Retained original (O0)

`OriginalRetained` is the consuming no-transformation alternative of the
optimization boundary. It is not an optimizer result and claims no rewrite.

**Input and custody.** The boundary consumes exactly one `TargetSignedMonoCatProgram`
and reads the optimizer mode from the compilation's `CompilationSession`. On success
it moves that input, unchanged, into the `OriginalRetained` alternative of
`CertifiedOptimizedMonoCatProgram`. It rebuilds, re-derives and replaces no field:
not the module, the structures, the callable topology, the retained EffectAudit and
UsageLinearity reports, or the signing binding. The audited authority it publishes
is exactly the authority that signing accepted.

**Checker.** Before publishing, the boundary establishes only these facts, in this
proposed order, and reports the first that fails:

1. the session target's `NativeTargetIdentity` canonical bytes equal those in the
   signing binding (equal layouts or equal compact fingerprints are not enough);
2. for exactly the recorded consumed-component set that signing verified, each
   corresponding session policy value byte-equals the value referenced by the
   signing binding;
3. the session selects O0.

O0 neither extends that verified set to unconsumed session components nor supplies
a missing required component from the session. A difference in a consumed
semantic-policy component that is also part of the target identity (primitive
semantics) is reported as target substitution. Target admission remains independent
of whether an audit consumed a primitive-policy component.

**Prohibited under O0.** The boundary constructs no e-graph or saturation state, no
candidate or clone of the module, no planning cache, no physical costing or costing
profile, no planning-context or candidate fingerprint, no representation, ownership
or lowering trial, and no trial report. It mints no optimization-completion,
candidate-validation, preservation or correspondence certificate. An implementation
that initializes any of these under O0 violates this contract, even when its output
bytes are identical.

**Refusal.** A failed check rejects without a successor and returns the signed input
unchanged. Target substitution and policy substitution are distinct errors.
**PENDING G7:** the R1 proposal refuses a search request that cannot be served and
never reports it as `Disabled`. Its proposed availability rule requires the certified
search route; the `categorical-egraph-pilot` feature alone would not make that route
available. D-G7a's availability definition and D-G7b's default-session behavior are
not selected by this draft. This pending clause is not final contract authority.

**Disposition report.** The deterministic semantic report records the disposition
`OriginalRetained`, its reason, and the signing binding it retained. It has no field
for a candidate, a transformation or preservation certificate, correspondence
evidence, a changed-record set or an optimizer fingerprint. Elapsed time and other run
data belong to the execution receipt. Downstream artifact identity does not depend on
the reason.

**Reasons.** `Disabled` means the session selected O0; it is the only reason W1-O0
publishes. `NoAcceptedImprovement` and `InterruptedWithValidRetainedInput` exist only
on the search route. Search may retain the original only while it still owns the
consumed input safely; no API reconstructs a lost predecessor.

**Same gates.** The retained original passes exactly the same classification,
ownership, SSA, LIR validation, cleanup, legalization and backend gates as a
transformed result. It is never evidence for an applied transformation, for the
search route or for the Certified Optimizer Demonstration.

## Reconnection

Representation classification consumes only certified optimized authority, of either
alternative. It applies identical checks to both, and it never branches on the
disposition kind or reason to skip, weaken or cache-bypass a check.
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

Signing and the optimization boundary reject, at the named boundary and without a
successor:

| Case | Boundary | Rejection |
|---|---|---|
| Input not produced by the preceding phase | Type system | Does not compile |
| Usage subject bound to a different EffectAudit owner | Signing | Foreign audit |
| Usage subject whose identity does not recompute from its canonical bytes | Signing | Stale subject |
| Retained EffectAudit or usage report differing from the identity bound by the subject | Signing | Stale report |
| Session semantic policy differing in a required audit-consumed component from its recorded value | Signing | Policy mismatch |
| Required audit-consumed component without an audit record | Signing | Unrecorded policy; never supplied by signing |
| Audit reads policy without recording the component at audit time | Audited publication and capability-bypass verification | No valid audited publication; seal and checked negative required, NOT RUN |
| Corrupt target identity, or a runtime or primitive identity other than those named in the target-signing association | Signing | Target or execution-contract rejection |
| Session target differing from the signing binding, including equal layouts or equal compact fingerprints | Optimization boundary | Target substitution |
| 2b: equal session target, but a nonprimitive component in the verified consumed set differs from the signing binding | Optimization boundary | Policy substitution; input returned unchanged. If the verified nonprimitive set is empty, row 2b is N/A for that explicit reason, never a pass or a silently empty selection; reactivate at the first qualifying verified nonprimitive component |
| Trial, pass-through or other non-boundary artifact presented as a disposition | Type system | Does not compile |
| Transformation evidence on a retained original | Type system | Does not compile |
| O0 publisher initializes any prohibited optimizer, planning or trial state | Optimization-boundary verification | Invalid retained-original publisher; owning source seal and applicable witness must reject it |
| **PENDING G7:** search requested where search is unavailable | Optimization boundary | Proposed refusal; never reported as `Disabled`; availability/default decisions pending |

Each case reports one deterministic first error under the boundary's fixed check
order once that pending design choice is decided. Test-only regression artifacts
never convert into a target-signed artifact or a disposition.

The type-system rejection and unrepresentability requirements cover **non-test
builds under every feature set**, including pilot and all-feature combinations.
They are draft design requirements, not verified facts. In `cfg(test)` builds,
regression types may exist only under the explicit regression-route separation and
source seals of the pending D-F1 design; no test adapter may manufacture a successor
from a regression or trial artifact. Feature selection never opens such a conversion.

All successor tests and seals are NOT RUN. Positive signing/O0 rows remain blocked
until their genuine predecessor and consumption records exist; under R-a they are
also blocked until C10. Row 2b's N/A state requires an explicit empty-verified-set
reason and a reactivation condition, not a passing result. A required-component
omission always remains a rejection subject. No successor-positive test can be
invented from regression-route evidence or a session-supplied record.

A checked retained original under O0 succeeds without any optimizer capability being
present, and passes every downstream gate unchanged, once its prerequisites and
the applicable pending decisions are satisfied.

Crucibles include pure accepted rewrites, checked/status-bearing dropped-subterm
rejection, branch-region isolation, candidate audit rerun, equal-layout distinct
target rejection, checked retained original under O0 (no optimizer state is
initialized, and downstream identity does not depend on the retention reason), and unchanged
interpreter/JIT results plus normalized resource traces.

## Exit gate

The optimization boundary runs after all semantic audits and exact target signing.
It publishes either the checked retained original of the exact signed input or a
transformed candidate in which every selected change has current audit authority.
Classification consumes only that result, and no pre-audit transformation can alter
the operational skeleton.

This exit gate is a successor requirement, not an assertion that it is achieved.
D-F12e is deferred: there is no new production caller of signing, no movement of the
existing cutoff and no installation of its Phase B seal in this draft. Until a
separate owner-authorized reopening, downstream successor evidence may only compose
genuine successor entries directly in tests after the required gates, including C10
under R-a; it cannot use regression-route types or drivers as successor evidence.

D08's correspondence and audit-validity rules, D09's W1-OPT budget split of charged
exhaustion from interruption, and the retained time/memory wording in the main
optimizer paragraph remain W1-OPT work. This draft does not close D09, select G7,
choose policy values, or install the N5 typestate successor and its report-carrier
design.

## Draft input bindings

SHA-256 values bind the original R1 inputs read for the external assembly; the applied companion drafts have separate integration hashes:

| Input | SHA-256 |
|---|---|
| `docs/compiler/CERTIFIED_OPTIMIZER_PHASE_CONTRACT.md` (preserved base) | `5b83dc46c7352d26965882a7f26275ec9a3674557c58f54c960c1a63b0ebeeda` |
| R1 `ORIGINAL_RETAINED_AMENDMENT_DRAFT.md` | `d12c43dd5588d9e82168d1f76ca8d05c68e5e97595fb2b078ede89c6146d935d` |
| R1 `TARGET_SIGNING_ASSOCIATION_DRAFT.md` | `6c125fe6c0f10669e8635c7b0066abb4dbfa133db9ef91103b5a69c633d0716e` |
| R1 `TRANSITION_REJECTION_MATRIX_DRAFT.md` | `635f2358e012f30a6fd7b8e6043249f97e664e75b2fcc842b6f32e99a0671936` |
| R1 `STOPS_AND_GAPS.md` (decision-register context) | `c320fecc23f0c3fe342ef296408671f80aaee2e2d18d5d3349b904b95747b4bd` |

R1 paths are under `C:/Users/grego/.codex/reviews/2026-10-01-CLAUDE-A-TARGET-O0-DRAFTS-R1`.
The assembly worker wrote only its external postimage. Codex A applied this draft and its companion documents separately; integration receipts preserve the original worker output. The base optimizer and typestate files and all Rust remain unchanged. No build or native test was run for this documentation work.
