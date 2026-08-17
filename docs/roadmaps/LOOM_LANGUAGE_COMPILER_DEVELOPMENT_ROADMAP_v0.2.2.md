# Loom Language and Compiler Development Roadmap

**Version:** 0.2.2  
**Date:** 2026-08-15  
**Status:** Proposed execution authority after target-spec approval  
**Governing specification:** `docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md`  
**Requirement profile map:** `docs/spec/LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.2.tsv`  
**Requirement digest manifest:** `docs/spec/LOOM_TARGET_REQUIREMENT_DIGESTS_v0.3.2.tsv`  
**Scope:** Loom language, Semantic Kernel/compiler integration, standard library, runtime, validated LIR, JIT, AOT, and conformance  
**Explicitly excluded:** MAE, SRE, LoomLab, and their V2 authority/promotion programs

---

## 0. Purpose

This roadmap converts the target specification into bounded, independently reviewable development packages. It is a dependency and authority plan, not a calendar estimate.

The governing workflow is:

```text
semantic contract
    -> executable sub-specification
    -> positive and negative tests
    -> implementation
    -> source-to-execution vertical
    -> commit-pinned conformance evidence
```

Recovered source supplies algorithms, fixtures, behavior, diagnostics, and implementation lessons only after the current semantic, typestate, ownership, status, and evidence boundaries are fixed. Historical code is never authoritative merely because it once compiled.

### 0.1 Audited authority split

SPEC-R0 identified the following authorities at the audited commits:

```text
Current executable compiler authority:
    C:\Users\gregg\Loom-release-repair
    audited HEAD: 69f15d6

Current Semantic Kernel / MasterGraph authority:
    C:\Users\gregg\Loom-semantic
    audited HEAD: 79548b4

Publication snapshot:
    C:\Users\gregg\Loom-public-export
    audited HEAD: 953b7c5

Historical recovery worktree:
    C:\Users\gregg\Loom-historical-recovery

Exact recovered source reservoir:
    C:\Users\gregg\Bertram-R0\extracted
```

Codex MUST re-check every HEAD, branch, worktree relation, dirty path, and unique commit before the first write. These hashes are evidence, not permission to overwrite later work.

### 0.2 Program success condition

The first redevelopment program succeeds when Loom demonstrates one coherent source-to-native path in which:

- source modules link deterministically;
- program-local value spaces and AVSs receive stable canonical semantic identities;
- rank-1 generic value spaces specialize exactly;
- user-defined finite AVSs construct and match through categorical `Case`;
- semantic signatures, callable topology, effects, failure, resources, usage, and linearity pass mandatory audits;
- the main optimizer runs only after those audits and target signing;
- optimizer candidates replay or rerun every affected audit;
- `Vector<A>` supports source-visible construction, consuming map, and `fold_left_borrowed`;
- both direct structured and managed-element Vector profiles pass;
- represented values receive exact ownership and cleanup plans;
- canonical LIR agrees with the reference interpreter and native JIT;
- unsupported features fail closed with accurate diagnostics;
- public claims are generated from a commit-pinned conformance manifest.

MAE, SRE, and LoomLab may later consume this substrate. They are not dependencies of ordinary language/compiler correctness.

### 0.3 Bertram-review hardening carried by v0.2.1

The Bertram/Gemini reviews do not change the wave order. They add explicit acceptance criteria inside the existing packages:

- Wave 1: pre-audit rewrite firewall; region-scoped optimizer assumptions; transitive borrow roots; callable capability derivation; witnessed nonreturning terminals.
- Wave 2A: recursive-specialization knot tying and callee-discharge semantics for fold failure.
- Wave 2B: arm-entry consuming-pattern ownership transactions and nonsemantic-byte opacity for stored-tag AVSs.
- Wave 3A: tail-ownership rotation for iterative `List` destruction without compensating RC traffic.
- Wave 4: offline `tools/lean_semantic_import/`, exact closed universe substitutions, and no blanket universe-to-`Level_0` collapse.
- Wave 5/runtime: canonicalization at raw-byte-observable FFI/serialization boundaries and a conditional noescape interior-borrow fast path.

These are conformance hardenings, not new research programs or reasons to resequence development.

### 0.5 Recovered primitive-capability reconciliation

The historical “Language Primitives (Master Reference)” is preservation
evidence, not a modern primitive namespace. Its complete disposition is
normatively linked through:

```text
docs/roadmaps/LOOM_PRIMITIVE_RESTORATION_MATRIX_v0.1.md
```

The matrix separates target-independent kernel semantics, exact runtime
intrinsics, derived source forms, Pure-Loom libraries, MasterGraph
theories/models, evidence-authorized optimizer recognition, target-specific
profiles, static-only proof infrastructure, research systems, and superseded
representations. No recovered capability may be silently dropped, but recovery
does not grant core-primitive status.

### 0.4 Pre-freeze reconciliation carried by v0.2.2

The final Codex review keeps the wave sequence intact but adds:

- canonical authority-package installation, requirement digests, and change manifests in W0-B;
- a new W0-RT0 baseline runtime ABI package required before target signing or managed public verticals;
- protocol-level callable usage contracts and predecessor-sensitive borrow-root joins in Wave 1;
- an `OperationalSkeletonFingerprint` gate for the deterministic pre-audit normalizer;
- semantic status-partial Vector fold notation, an exact call-entry ownership commit, and infallible accumulator failure discharge in Wave 2;
- public-preview host-result marshalling rules for inactive/padding bytes;
- precise recursive specialization dispositions and migration of greatest-fixed-point implementation to Wave 3;
- total universe substitutions and policy/specialization identity clarification in Wave 4;
- an additive Wave-5 expansion of the already frozen runtime ABI rather than defining the ABI for the first time.

---

# Part I — Program Governance

## 1. Establish one integration authority

### ROADMAP-GOV-001 — Read-only Git/worktree census

Before any merge or implementation, Codex records for every Loom folder:

- absolute path;
- repository versus linked worktree status;
- common Git directory;
- current branch and exact HEAD;
- upstream/tracking branch;
- dirty and untracked state;
- reachable tags;
- commits unique to that line;
- merge-base and ancestry relationships;
- intended role inferred from evidence;
- generated/recovery evidence that must remain isolated.

**Deliverable:** `LOOM_WORKTREE_AUTHORITY_CENSUS.md`

**Gate:** No write begins until one integration line is named and every pre-existing dirty file is accounted for.

### ROADMAP-GOV-002 — One writable integration worktree

Create one writable integration worktree based on the strongest executable compiler line, expected to be `Loom-release-repair` unless the census proves otherwise.

Then import the reviewed Semantic Charter/Kernel and MG1–MG4 implementation/tests from `Loom-semantic` using the safest history-preserving method established by the census:

```text
clean merge
or reviewed cherry-picks
or source-preserving port with commit provenance
```

Do not indiscriminately flatten every branch.

Suggested names:

```text
branch:
    codex/language-compiler-v0.3

worktree:
    C:\Users\gregg\Loom-language-compiler-v03
```

The exact name is not normative. One writable integration authority is.

### ROADMAP-GOV-003 — Preserve architectural separation inside one workspace

Unifying the development workspace does not merge semantic and physical authority.

```text
MasterGraph / Semantic Kernel
    stable target-independent meaning
        |
        | controlled compilation-session bridge
        v
Compiler semantic artifacts
    specialization and audited operational meaning
        |
        v
Representation / ownership / LIR
    target-bound physical realization
```

The MasterGraph crate may not depend on representation IDs, ownership atoms, LIR IDs, target layouts, Cranelift entities, or runtime pointers.

### ROADMAP-GOV-004 — Recovery-source quarantine

`Bertram-R0\extracted` and all staging/evidence directories remain immutable.

Whenever historical code is reused:

1. identify exact source path and generation;
2. state target requirements it is intended to satisfy;
3. extract tests, fixtures, semantics, and algorithms first;
4. port through current APIs rather than copying obsolete infrastructure wholesale;
5. record rejected historical assumptions;
6. preserve provenance in commit messages and review reports.

**Deliverable:** `HISTORICAL_SOURCE_PORT_LEDGER.tsv`

Suggested columns:

```text
historical_path
historical_generation
target_path
target_requirements
reuse_kind
changes_required
tests_recovered
architectural_rejections
commit
```

### ROADMAP-GOV-005 — Atomic development packages

Every package receives:

- a bounded sub-specification or approved amendment;
- a focused commit series;
- positive and compile-fail tests;
- architecture guards;
- a deterministic conformance report;
- no unrelated cleanup.

A package is incomplete if its code works while its mandatory typestate can still be bypassed.

### ROADMAP-GOV-006 — Status vocabulary

Roadmap items use only:

```text
NOT_STARTED
SPEC_IN_REVIEW
TESTS_RED
IMPLEMENTATION_IN_PROGRESS
VERTICAL_PASSING
CONFORMANCE_COMPLETE
BLOCKED_BY_DECISION
DEFERRED
SUPERSEDED
```

“Implemented” means `CONFORMANCE_COMPLETE`, not “a source file exists.”

---

## 2. Cross-cutting engineering rules

### 2.1 Authority-first development

When current code, target requirements, and recovered behavior differ:

1. preserve the Semantic Charter/Kernel boundary;
2. preserve stronger current typestate, validation, ownership, and status guarantees;
3. decide whether the historical behavior remains desired;
4. update the sub-spec before adapting implementation;
5. never weaken a current invariant merely to make old code fit.

### 2.2 No pass-through proof states

A distinct output typestate exists only when a pass:

- performs a real transformation or complete validation;
- owns a closed invariant set;
- has focused rejection tests;
- is required by downstream public constructors;
- cannot be bypassed through another production API.

This applies especially to semantic signature derivation, `CallableMaterialization`, `EffectAudit`, and `UsageLinearityAudit`.

### 2.3 Three operational dimensions remain separate

The compiler separately represents:

```text
SemanticEffectSignature
FailureAndTotalitySignature
ResourceObservationSummary
```

I/O and user-visible mutation are semantic effects. Recoverable status production belongs to failure/totality. Allocation points, resource failure, and user-observable finalizer/lifetime behavior belong to the resource summary. Ordinary RC traffic is not a semantic effect by default.

### 2.4 Validator-first extension

Before adding any represented operation or LIR instruction, define:

- exact semantic signature;
- semantic effects;
- failure/totality;
- resource behavior;
- usage obligations;
- ownership transfer;
- validator rules;
- reference-interpreter semantics;
- JIT lowering;
- malformed-artifact tests.

Backend implementation without validator and interpreter coverage is not accepted.

### 2.5 Fail-closed verticals

Every vertical tests:

- unresolved semantic parameters;
- stale or ambiguous model/evidence selection;
- unsupported representation;
- malformed constructor-path/discriminant map;
- missing effect/failure/resource/usage records;
- ownership mismatch;
- forced allocation/status failure;
- invalid LIR topology;
- attempt to bypass the canonical pipeline.

### 2.6 Correctness before optimization

Do not add nursery allocation, body sharing, new fusion, branching recursive storage, or layout heuristics while the corresponding baseline vertical is incomplete.

Candidate zero remains available and passes every validator independently.

### 2.7 Canonical interpreter scope

The dense-memory LIR interpreter must execute every instruction and terminator reachable from the canonical `CompilationSession` pipeline.

Test-only native kernels, backend proof harnesses, and specialized emitters outside canonical LIR use separate explicit oracles. They are not forced into the LIR interpreter.

### 2.8 Recoverable versus fatal failure

Keep distinct:

```text
Recoverable status:
    checked arithmetic
    bounds failure
    allocation failure
    I/O failure
    validated external-input failure

Process-fatal invariant:
    corrupted published discriminant
    impossible descriptor identity
    sealed backend-authority violation
```

Recoverable exits execute exact cleanup. Fatal terminals have no continuation and no recoverable cleanup promise.

---

### 2.9 Primitive restoration and retrofit cost

“Semantic primitive” does not imply dedicated source syntax. Tuples,
application, pattern matching, named recursion, and conditionals may elaborate
to target-independent product, coproduct, callable, `Case`, `Fix`,
`CurrentClosure`, and `Iterate` forms.

Capabilities are restored at their narrowest honest layer. In particular:

- named AVSs and their operations are normally Pure-Loom declarations;
- theories/models and their laws remain MasterGraph authority;
- recognizing a library morphism does not turn it into an intrinsic;
- optimizer laws require exact operation identities and accepted evidence;
- SIMD remains target-specific and cannot redefine Loom numeric foundations;
- MAE, SRE, LoomLab, and research structures remain outside ordinary `loomc`.

Easy later additions include another exact registered intrinsic, Pure-Loom
function, or evidence-authorized recognition rule. Hard retrofits include
fixed-constructor parameters, recursive-schema identities after semantic
recursion has been erased into layout, coinductive/final-coalgebra authority,
typed staging/quotation/hygiene, source-visible dynamic model lifecycle, and
semantic usage/linearity after physical ownership has displaced it. Every wave
must preserve the architectural hooks for the latter without claiming them
implemented.

# Part II — Dependency Graph

## 3. Program waves

```text
WAVE 0 — Authority + unified workspace + MG identity core
         primitive semantics + canonical interpreter baseline
    |
    v
WAVE 1 — Semantic signatures + callable topology
         effect/failure/resource audit + usage/linearity audit
         target signing + target-bound certified optimizer
    |
    v
WAVE 2A — Program-local semantic identity + rank-1 generics
          borrowed Vector fold
    |
    v
WAVE 2B — Finite AVSs + constructor patterns + minimal stdlib
          direct and managed public verticals
    |
    +--------------------> CORE PUBLIC-PREVIEW GATE
    |
    v
WAVE 3A — Linear-tail recursive AVSs + stack-safe List destruction
    |
    v
WAVE 3B — Recursive stdlib; branching AVSs only after no-fail drop design
    |
    v
WAVE 4 — Global MasterGraph bridge + controlled Lean import
    |
    v
WAVE 5 — Managed String + exact Rational + versioned runtime/FFI
    |
    v
WAVE 6 — AOT from BackendLegalLirModule
    |
    v
WAVE 7 — Fixed-constructor theories + branching recursive forms
         continued-fraction Real + optional physical optimizations
```

### 3.1 Safe limited parallelism

Safe:

- Wave-1 contract writing may be divided among reviewers, but shared artifacts and the three operational dimensions must be reconciled jointly.
- String and Rational design may proceed during Wave 3 after runtime/usage contracts stabilize.
- AOT design may begin after Wave 1 and backend-legal LIR stability if it does not divert Wave 2.

Unsafe:

- implementing AVS patterns before usage modes;
- applying the main optimizer before audited summaries;
- implementing branching recursive storage before a no-fail destruction contract;
- integrating Lean into compiler resolution before the global bridge contract;
- implementing `Functor1<F>` before the rank-1 public vertical;
- allowing SRE or historical Pathfinder to choose ordinary representations.

---

# Part III — Wave 0: Authority, Shared Identity, Primitive Semantics, and Baseline

## 4. W0-A — Worktree and branch authority

### Tasks

1. Run the complete read-only census.
2. Identify compiler fixes unique to `Loom-release-repair`.
3. Identify semantic/MG commits unique to `Loom-semantic`.
4. Confirm whether histories permit merge, cherry-pick, or reviewed port.
5. Select the integration base and record why.
6. Create one writable integration worktree.
7. Create immutable baseline references before writes.
8. Protect original worktrees as reference evidence.

### Exit gate

- one integration HEAD is named;
- every dirty path and unique commit is accounted for;
- no compiler or semantic authority is orphaned.

---

## 5. W0-B — Canonical authority package and conformance installation

### Canonical repository paths

```text
docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md
docs/roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.2.2.md
docs/spec/LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.2.tsv
docs/spec/LOOM_TARGET_REQUIREMENT_DIGESTS_v0.3.2.tsv
docs/audits/LOOM_REQUIREMENT_CHANGE_MANIFEST_v0.3_to_v0.3.1.tsv
docs/audits/LOOM_REQUIREMENT_CHANGE_MANIFEST_v0.3.1_to_v0.3.2.tsv
```

The historical `docs/specfications/**` tree remains archival. Older unversioned or superseded target/roadmap drafts are moved to a clearly named history/archive location or receive an explicit superseded header; they do not remain adjacent to current authority without disposition.

### Tasks

1. Install the complete canonical authority package at the exact paths above.
2. Verify every installed file byte-for-byte against the package manifest before any implementation write.
3. Create `LANGUAGE_COMPILER_CONFORMANCE_MATRIX.tsv` with one row per `TARGET-*` requirement keyed by:
   - specification version;
   - requirement ID;
   - normative text digest.
4. Generate/verify the requirement profile map and digest manifest from the installed target.
5. Generate change manifests against every prior target release used by existing conformance evidence.
6. Mark each changed requirement's prior conformance row `REVALIDATION_REQUIRED`.
7. Map current code/tests to every already implemented requirement.
8. Mark missing phases and language features honestly.
9. Correct stale String, Rational, AVS, triad, AOT, and Lean claims.
10. Add CI validation for:
    - requirement uniqueness;
    - profile coverage;
    - digest reproduction;
    - change-manifest completeness;
    - canonical path/version consistency.
11. Record every prior draft as retained-history, superseded, or deleted-after-verification.

### Exit gate

- every v0.3.2 requirement appears exactly once in profile, digest, and conformance matrices;
- every digest reproduces from the installed normative section;
- every changed requirement has an explicit revalidation disposition;
- no implemented claim lacks tests and a named commit;
- no new normative document sits in the historical misspelled archive;
- the worktree contains one unambiguous current target and roadmap pair.

---

## 6. W0-C — Import MG1–MG4 as an isolated workspace crate

**Sub-spec:** `SEMANTIC_IDENTITY_SUBSTRATE_SPEC.md`

### Tasks

1. Bring current Semantic Charter/Kernel documents and MG1–MG4 source/tests into the integration workspace.
2. Preserve history through the strategy selected by W0-A.
3. Keep MasterGraph target-independent and physically uncoupled.
4. Run all MG1–MG4 tests unchanged.
5. Expose a reviewed identity-core API for:
   - stable declaration keys;
   - semantic-content fingerprints;
   - canonical byte encoding;
   - owner-relative declaration bundles;
   - recursive declaration groups;
   - collision defense.
6. Record exact imported commits and changed paths.

### Exit gate

- compiler and MG suites run from one workspace;
- MG remains semantically isolated;
- identity-core APIs are available for Wave 2;
- global compiler resolution is still disabled.

---

## 7. W0-D — Primitive semantic reconciliation

**Sub-spec:** `PRIMITIVE_SEMANTICS_AND_STATUS_SPEC.md`

### Tasks

1. Inventory primitive behavior in Cat evaluation, constant folding/e-graph, LIR interpreter, JIT, and tests.
2. Define stable identities for checked, wrapping, and saturating arithmetic.
3. Make checked arithmetic `StatusPartial` with exact failure cases.
4. Restrict associativity and reassociation evidence to exact eligible primitive identities.
5. Migrate the public default to checked semantics, or version an explicit transition profile.
6. Add counterexample tests showing checked addition is not associatively interchangeable under observable overflow.
7. Add boundary tests for `MAX`, `MIN`, division overflow, division by zero, negation, and shifts.
8. Include primitive-semantics version in target signing and artifact fingerprints.

### Exit gate

- evaluator, optimizer, interpreter, and JIT agree for every primitive identity;
- checked arithmetic cannot inherit wrapping laws;
- no source spelling ambiguously denotes multiple semantics.

---

## 8. W0-RT0 — Baseline runtime ABI identity

**Sub-spec slice:** baseline sections of `RUNTIME_FFI_SPEC.md`

### Purpose

Freeze the runtime contract already required by target signing, native callables, managed vectors, status propagation, fatal terminals, and JIT host results. Wave 5 extends this ABI; it does not define it for the first time.

### Tasks

1. Inventory the current native JIT/runtime entry points and caller assumptions.
2. Define one versioned `RuntimeAbiIdentity`.
3. Freeze:
   - runtime-context and hidden-environment parameters;
   - flattened argument and result-area convention;
   - success-only result publication;
   - `LoomStatus` encoding and status propagation;
   - allocation, raw free, retain, release, and RC semantics;
   - descriptor lookup and drop entry points;
   - witnessed fatal-terminal entry;
   - host result ownership and artifact lifetime.
4. Select and name the baseline `ThreadingProfile`:
   - thread-confined/non-atomic RC; or
   - atomically shared RC under an exact concurrency contract.
5. Define callback and re-entrancy rules under that profile.
6. Include runtime ABI, threading profile, and primitive-semantics identities in target signing and artifact fingerprints.
7. Add mismatch tests rejecting target-signed artifacts built against a different ABI/threading profile.
8. Add host-result tests proving untouched result areas on failure and exact host cleanup on success.

### Exit gate

- Wave 1 can target-sign against one exact runtime ABI identity;
- managed closure/vector/AVS tests use the same status/result-area and ownership contract;
- no cross-thread sharing or callback re-entrancy is assumed beyond the selected profile;
- Wave 5 is explicitly an additive/breaking versioned extension of this baseline.

---

## 9. W0-E — Canonical pipeline and LIR interpreter baseline

**Sub-spec:** `LIR_REFERENCE_INTERPRETER_CONTRACT.md`

### Tasks

1. Identify every public compiler entry point.
2. Make one `CompilationSession` route canonical.
3. Classify alternate raw/backend paths as private, test-only, or prohibited.
4. Confirm current implemented wrappers are sealed or record gaps.
5. Run the complete current test matrix under pinned features/toolchain.
6. Audit the interpreter against canonical-pipeline LIR.
7. Fill interpreter gaps required by existing canonical JIT tests.
8. Require typed/symbolic discriminant semantics; the interpreter must not need unsafe host pointer casts or untyped host-memory inspection.
9. Assign separate oracles to test-only native kernels.
10. Stabilize CatGraph, MonoCat, and LIR printing where needed.
11. Bind interpreter executions to the W0-RT0 runtime ABI/status identity where calls, results, or fatal terminals are modeled.

### Exit gate

- one canonical pipeline reaches JIT;
- raw LIR cannot reach production backend entry;
- current test matrix is reproducible;
- canonical interpreter coverage is complete;
- runtime ABI mismatch is rejected rather than guessed;
- baseline commit and evidence manifest are tagged.

---

# Part IV — Wave 1: Semantic Audit and Target-Bound Optimization Chain

## 10. Shared Wave-1 artifact chain

```text
EvidenceErasedMonoCatModule
    -> SemanticSignatureDerivation
SemanticallyTypedMonoCatModule
    -> CallableMaterialization
CallableMaterializedMonoCatModule
    -> EffectAudit
EffectAuditedMonoCatModule
    -> UsageLinearityAudit
UsageAuditedMonoCatModule
    -> TargetSigning
TargetSignedMonoCatModule
    -> Main Certified Optimizer
CertifiedOptimizedMonoCatModule
    -> RepresentationClassification
RepresentationClassifiedMonoCatModule
    -> OwnershipElaboration
LowerableMonoCatModule
```

A tiny pre-audit canonicalizer may remain only for a closed intrinsic structural rule set. It is not the main optimizer.

Shared records:

```text
CallableTopologyId
CallableProtocolId
SemanticEffectSignature
FailureAndTotalitySignature
ResourceObservationSummary
UsageCapability
UsageObligation
BorrowRegion
LoopBackedgeUsagePlan
LoopBackedgeOwnershipPlan
CaseRegion / DecisionRegion
```

---

## 11. W1-SIG — Semantic signature derivation

### Tasks

1. Introduce sealed `SemanticallyTypedMonoCatModule` after evidence erasure.
2. Require exact concrete signatures for every reachable node, helper, constructor, callable protocol, and definition.
3. Remove fabricated sentinel or layout-derived signatures.
4. Add missing/wrong-signature rejection tests.
5. Make all later passes consume only this artifact.

### Exit gate

- no executable MonoCat node reaches callable materialization without an exact signature;
- classifier/lowerer do not fill semantic signatures opportunistically.

---

## 12. W1-CM — Callable topology and usage-contract materialization

**Sub-spec:** `CALLABLE_MATERIALIZATION_CONTRACT.md`

### Initial boundary

Retain helper creation already performed correctly by monomorphization. The new pass becomes authoritative for topology, protocols, logical captures, recursion SCCs, call-site categories, and protocol-level usage contracts.

### Edge forms

```text
Direct(DefinitionId)
RecursiveCurrent(DefinitionId)
Indirect {
    protocol: CallableProtocolId,
    closed_candidates: Optional<ordered DefinitionId set>
}
```

### Tasks

1. Replace the pass-through stub with a consuming transformation/validation.
2. Introduce sealed `CallableMaterializedMonoCatModule`.
3. Give every callable construction a deterministic code/helper identity.
4. Give every callable value an exact `CallableProtocolId`.
5. Attach one `CallableUsageContract` to every protocol:
   - invocation multiplicity;
   - environment consumption;
   - duplicable/discardable bounds;
   - capture lifetime class;
   - escape policy.
6. For closed candidate sets, compute the conservative meet of candidate usage capabilities.
7. For open indirect protocols, require a declared conservative contract and prove every admitted candidate conforms.
8. Compute logical capture sets/paths independently of environment layout.
9. Validate direct, recursive-current, and indirect invocation.
10. Validate recursion SCCs and `CurrentClosure` without self-retention.
11. Stop representation classification from rediscovering callable topology.
12. Preserve current closure behavior through characterization tests.

### Rejection tests

- missing helper identity for construction;
- missing protocol or usage contract for value;
- dangling direct target;
- incomplete capture path;
- capture of erased evidence;
- accidental `CurrentClosure` retain;
- protocol/signature mismatch;
- concrete capture plan more permissive than protocol usage contract;
- incompatible candidates admitted to one open indirect protocol;
- physical layout data in the topology artifact.

### Exit gate

- every first-class callable has explicit topology, protocol, and conservative usage contract;
- dynamic calls need not invent one statically known target;
- AVS capability derivation can consume protocol-level callable capability without per-value guessing;
- no physical layout or ABI choice has occurred.

---

## 13. W1-EA — Effect, failure, and resource audit

**Sub-spec:** `EFFECT_AUDIT_CONTRACT.md`

### Tasks

1. Define the three exact record families.
2. Define observability for the first profile.
3. Derive records over complete callable topology.
4. Validate call-site compatibility and strict evaluation order.
5. Validate branch and loop joins.
6. Consume primitive failure semantics from W0-D.
7. Keep ordinary RC traffic out of semantic effects.
8. Model allocation/finalizer/resource behavior in `ResourceObservationSummary`.
9. Expose target-independent branch-refinement creation.
10. Produce sealed `EffectAuditedMonoCatModule` and deterministic reports.
11. Publish one open, exact primitive-operational registry keyed by stable
    `PrimitiveId`, with separately addressable effect, failure/totality, and
    resource records.
12. Require exactly one record for every source-reachable intrinsic; unknown,
    missing, duplicate, or reserved/deferred source-reachable identities fail
    closed.
13. Forbid defaults to Pure, ProvenTotal, or AllocationNeutral. Ordinary
    Pure-Loom library morphisms derive summaries through definitions and
    callable topology, not intrinsic registration.
14. Keep interpreter step/call-depth and callable-occurrence budgets as compiler
    or oracle controls; they never become primitive or program failure.
15. Treat the W1-SIG effect field as one-way compatibility validation. EA is the
    downstream operational authority and a declared `Pure` constraint rejects
    discovered I/O or mutation.

### Rejection tests

- pure claim over I/O or user-visible mutation;
- checked operation declared total;
- reordered failure or I/O;
- allocation-neutral claim over allocating code;
- retain/release promoted to semantic effect without profile authority;
- illegal branch/loop join;
- proposition inferred from ordinary Boolean output.
- source-reachable intrinsic with no exact operational record;
- primitive silently defaulted to pure, total, or allocation-neutral;
- compiler/oracle exhaustion inserted into program failure authority.

### Exit gate

- every reachable definition has all three records;
- every source-reachable intrinsic has exactly one extensible exact registry
  record;
- no later phase recomputes operational authority ad hoc.

---

## 14. W1-UL — Usage and linearity audit

**Sub-spec:** `USAGE_LINEARITY_AUDIT_CONTRACT.md`

### Tasks

1. Implement the 2×2 capability matrix.
2. Derive finite nonrecursive product/coproduct capabilities structurally.
3. Freeze the recursive-capability equation interface, monotonicity/variance rules, and rejection policy; defer actual greatest-fixed-point execution to W3-LIST-REP.
4. Emit stable `UsageObligation` records.
5. Validate duplicate, discard, consume, borrow, and promotion.
6. Validate branch joins and structural refinement scope.
7. Represent differing-root borrow joins with predecessor-sensitive `BorrowRootExpr::Phi`, or reject/promote them; never select one predecessor root silently.
8. Construct only target-independent `LoopBackedgeUsagePlan`s.
9. Validate captures and dictionary-method escape against `CallableUsageContract`.
10. Flatten nested borrow provenance to the ultimate lifetime-owning root while retaining exact semantic projection paths.
11. Preserve obligation discharges through LIR validation and DCE.
12. Require sealed witnessed `Unreachable` / fatal terminals so optimization cannot bypass relevant or linear obligations.
13. Produce sealed `UsageAuditedMonoCatModule`.

### Rejection tests

- duplicated affine/linear value;
- abandoned relevant/linear value on recoverable path;
- fake sink treated as consumer;
- use after consume;
- borrow escape without promotion;
- incompatible join;
- differing-root borrow join without `Phi`, promotion, branch retention, or rejection;
- simultaneous old/new loop owner;
- partial transfer on failed next-argument preparation;
- RC handle copy treated as semantic duplication;
- destructor used on non-discardable value;
- nested field borrow whose immediate container is mistaken for the ultimate root;
- callable protocol/capture capability mismatch;
- caller-constructible unreachability/fatal witness;
- reachable bare `Unreachable` with live relevant/linear obligations.

### Exit gate

- current managed closure/dictionary/vector/sum paths receive semantic usage proofs;
- finite AVS capability derivation is complete;
- recursive capability authority is frozen but not falsely claimed executable before Wave 3;
- LIR ownership remains the later physical proof.

---

## 15. W1-OPT — Target signing, optimizer migration, and physical loop plans

**Sub-spec:** `CERTIFIED_OPTIMIZER_PHASE_CONTRACT.md`

### Tasks

1. Target-sign the audited artifact with target, W0-RT0 runtime ABI/threading identity, primitive-semantics, resource-policy, and physical-policy versions.
2. Move the main optimizer after target signing.
3. Replace any general pre-audit optimizer with a deterministic structural normalizer.
4. Define and independently compute `OperationalSkeletonFingerprint`, covering:
   - ordered execution events;
   - branch/decision topology;
   - binding and capture scopes;
   - failure points/order;
   - cleanup and publication boundaries;
   - usage-obligation boundaries;
   - relevant intermediate lifetimes/peak-live obligations;
   - divergence boundaries.
5. Admit a pre-audit normalization only when the skeleton fingerprint is unchanged.
6. Forbid pre-audit executable-subterm dropping/duplication/reordering, constant evaluation, case/projection elimination, dead-branch removal, and movement across failure/cleanup/publication/obligation scopes.
7. Require each main-optimizer candidate to declare affected callable/effect/failure/resource/usage/refinement records.
8. Replay a preservation certificate or rerun every affected audit.
9. Isolate branch-local refinements by structural region; no path-conditioned equality may union into a parent or sibling optimization region.
10. Bind assumption-dependent certificates to exact region, immutable value identity, effect-invalidation set, and `ScopedRefinementContext` fingerprints.
11. Use real downstream planning transactionally for target-bound candidate comparison.
12. Publish only a `CertifiedOptimizedMonoCatModule` with valid reports.
13. Run representation classification on the selected artifact.
14. Derive `LoopBackedgeOwnershipPlan` only after representation/ownership planning.
15. Guard against pre-audit or wrong-runtime-ABI optimizer entry.

### Exit gate

- target/runtime ABI identity exists before target-aware optimization;
- no stale audit summary survives a changed candidate;
- physical loop actions do not enter target-independent usage artifacts;
- current optimizer tests pass at the new placement;
- branch-local optimizer assumptions cannot contaminate siblings/parents or survive invalidating effects;
- every pre-audit change preserves the complete operational skeleton, not merely subterm order.

---

## 16. Wave-1 integration gate

Wave 1 is complete only when:

- all required artifacts are consuming and sealed;
- all pre-existing compiler/JIT tests pass through the chain;
- negative tests prove each boundary rejects malformed input;
- classifier accepts only the selected certified target-signed artifact;
- no production phase is an identity wrapper;
- architecture tests prove phase order cannot be rearranged or skipped.

Suggested checkpoint:

```text
language-compiler-v032-wave1-audited-target-optimizer
```

---

# Part V — Wave 2A: Program-Local Identity, Rank-1 Generics, and Vector Fold

## 17. W2-ID — Program-local semantic identity

**Sub-spec:** `SEMANTIC_IDENTITY_SUBSTRATE_SPEC.md`

### Tasks

1. Reuse the MG-derived identity core for source value spaces, AVSs, constructors, generic declarations, and recursive groups.
2. Build a compiler-local immutable semantic overlay without global MasterGraph lookup.
3. Map stable semantic keys to compilation-local IDs transactionally.
4. Prove insertion order, local IDs, source spans, and physical layout do not affect identity.
5. Keep global publication and resolution disabled until Wave 4.

### Exit gate

- Wave-2 declarations do not invent a temporary identity system;
- equal layouts never merge semantic declarations.

---

## 18. W2-GEN — Rank-1 typed generic value spaces

**Sub-spec:** `GENERIC_VALUE_SPACE_SUBSTITUTION_SPEC.md`

### Tasks

1. Replace stringly placeholders with rank-1 value-space parameter IDs.
2. Implement ordered declarations and exact substitutions.
3. Implement separate:
   - `SemanticSpecializationKey`;
   - `CompilationAuthorizationFingerprint`;
   - `ArtifactFingerprint`.
4. Validate signatures after substitution.
5. Reject unresolved executable parameters before evidence erasure.
6. Preserve distinct semantic specializations with equal ABI.
7. Implement transactional recursive-group specialization: reserve all member identities by group key/ordinal, expand through those reservations, validate completion, then publish atomically.
8. Distinguish:
   - same-key recursion resolved through the active reservation;
   - different-key polymorphic recursion, rejected in the current profile;
   - concurrent/re-entrant same-key requests, coordinated without incomplete observation, duplicate publication, or silent deadlock.
9. Prevent incomplete recursive reservations from entering shared specialization caches.
10. Leave an extension point for fixed-constructor parameters without enabling them.

### Crucibles

- `Identity<A>` for `Int` and `Bool`;
- `Pair<A,B>` with order-sensitive substitutions;
- `Vector<Pair<Int,Bool>>`;
- two equal-layout managed value spaces with distinct semantic keys;
- wrong arity, ambiguous model, unresolved universe, and stale authorization failures;
- `List<Int>`-style same-key recursive specialization terminates without infinite expansion;
- polymorphic recursive specialization fails with a specific diagnostic;
- concurrent/re-entrant same-key requests cannot observe an incomplete member;
- failed recursive-group expansion leaves no cache-visible placeholder or partially published member.

### Exit gate

- no string parameter is semantic authority;
- all executable MonoCat value spaces are concrete;
- recursive specialization publication is atomic and deterministic;
- no `F<_>` or `Functor1` machinery is required.

---

## 19. W2-VF — Canonical borrowed Vector fold

**Sub-spec:** `VECTOR_FOLD_AND_SOURCE_OWNERSHIP_SPEC.md`

### Initial semantic contract

```text
folder<A,S> :
    (Consume<S>, Borrow<A>) -> S
    with FailureAndTotalitySignature =
        StatusPartial(FolderFailure)

fold_left_borrowed<A,S> :
    (Borrow<Vector<A>>, Consume<S>, folder<A,S>) -> S
    with FailureAndTotalitySignature =
        StatusPartial(FoldFailure)
```

`StatusResult<S>` is not a Loom source value space. The physical ABI is the W0-RT0 result-area plus `LoomStatus` convention. A separate source wrapper may expose `Result<S,FoldError>`.

### Required semantics

- caller retains vector ownership;
- elements are borrowed;
- accumulator moves exactly once per iteration;
- folder effects, failure, and resources are explicit;
- order is strict left-to-right;
- call-target/protocol/ABI guards complete before ownership transfer;
- before call-entry commit, the driver owns `S`;
- successful call entry atomically transfers `S` to the folder;
- folder success publishes exactly one replacement `S`;
- folder recoverable failure infallibly discharges the old `S` and publishes no replacement;
- the driver treats the prior `S` as dead after non-success and cleans only driver-owned loop context;
- a relevant/linear `S` requires an infallible authorized failure/cancellation/protocol discharge;
- if discharge may fail, the canonical status-partial fold is inapplicable and a different explicit recovery-state result contract is required;
- no in-place reuse is required.

### Tasks

1. Expose supported `Vector<A>` at source level.
2. Connect rank-1 substitution and shared identity to element planning.
3. Lower fold with semantic and physical loop plans in their proper phases.
4. Implement the call-entry ownership commit as an indivisible validator transition.
5. Implement interpreter, LIR, JIT, and normalized ownership traces under W0-RT0.
6. Add forced pre-entry failure, callee failure, cleanup, double-drop, and infallible-discharge tests.
7. Keep unsupported element representations fail-closed.

### Crucibles

- `Vector<Int>` sum;
- `Vector<Pair<Int,Bool>>` direct structured fold;
- `Vector<Callable<Int,Int>>` or `Vector<Pair<Int,Callable<Int,Int>>>` managed-element fold;
- managed accumulator success and failure;
- relevant/linear accumulator exact use and failure discharge;
- empty vector and maximum bounded length.

### Exit gate

- source → Cat → MonoCat → audits → target → optimizer → LIR → interpreter/JIT passes;
- accumulator ownership has one authority before entry, after entry, on success, and on failure;
- semantic failure signature and native status/result-area behavior agree.

---

# Part VI — Wave 2B: Finite AVSs, Patterns, Minimal Stdlib, and Public Preview

## 20. W2-AVS — Finite Algebraic Value Spaces and patterns

**Sub-spec:** `ALGEBRAIC_VALUE_SPACE_AND_PATTERN_SPEC.md`

### Tasks

1. Implement named finite product/coproduct AVSs with shared identity.
2. Register constructor ordinal, fields, result application, and injection path.
3. Implement constructor values.
4. Implement wildcard, binder, literal, product, nested constructor, borrowing, and consuming patterns.
5. Validate exhaustiveness and redundancy.
6. Introduce `CaseRegion` / `DecisionRegion` structural identities.
7. Lower constructor choice to categorical `Case`.
8. Implement stored-tag representation maps.
9. Implement arm-entry consuming-elimination transactions: dispatcher selects/validates while parent remains live; selected arm atomically kills parent and publishes exactly active child obligations.
10. Preserve borrowing elimination as parent-live transitive-root borrows, including predecessor-sensitive root joins.
11. Enforce nonsemantic-byte opacity for inactive variant regions and padding.
12. Define public/JIT host-result extraction for AVSs:
    - typed field-wise extraction that ignores inactive/padding bytes; or
    - canonical zero-first result-area marshalling.
13. Prohibit raw-buffer semantic equality and wide reads of uninitialized envelopes.
14. Lower dense/sparse families through switch, balanced, or linear dispatch.
15. Add a sixteen-variant family crucible.
16. Define `Pair<A,B>`, `Option<A>`, and `Result<A,E>` as ordinary named finite
    AVSs over product/coproduct semantics. `None`, `Some`, `Ok`, and `Err` are
    declaration-owned constructor identities, never global opcodes.

### Exit gate

- source/Cat/interpreter/JIT outcomes agree;
- constructor identity is independent of discriminant;
- borrowed and consuming patterns produce correct distinct obligations;
- no recoverable failure can occur halfway through a consuming arm-entry ownership commit;
- JIT host results cannot observe inactive/padding bytes;
- semantic equality/hash behavior is independent of nonsemantic storage.

---

## 21. W2-STDLIB — Minimal Pure-Loom library

**Sub-spec:** `PURE_LOOM_STDLIB_SPEC.md`

### Required modules

- `Pair<A,B>` and explicit-association `Triple<A,B,C>`;
- `Option<A>`;
- `Result<A,E>`;
- `Either<A,B>`;
- supported `Vector<A>` operations;
- Bool/Int helpers naming exact primitive identities;
- preview-only console wrappers.

### Rules

- recover semantics/tests from Bertram/GB but port through current APIs;
- explicitly named map/fold operations do not require `Functor1`/`Foldable1`;
- opaque host helpers are never assumed pure or total;
- preview output does not imply full String support.
- concrete `Vector.map`, finite-AVS map helpers, filters, and folds are ordinary
  Pure-Loom morphisms unless an exact separately registered intrinsic is
  specified;
- optimizer recognition preserves the library declaration identity and does
  not reclassify the operation as a primitive;
- Wave 2 remains rank-1 and does not introduce generic `F<_>` constructor
  parameters.

---

## 22. W2-PREVIEW — Core public-preview vertical

**Sub-spec:** `PUBLIC_PREVIEW_RUNTIME_SURFACE_SPEC.md`

### Demonstration

One source program exercises:

- deterministic multi-module imports;
- `Option` or `Result` constructors and exhaustive `Case`;
- captured or dynamic callable behavior with explicit protocol usage contract;
- `Vector<Pair<Int,Bool>>` direct layout;
- one managed-element Vector evidence case;
- consuming map and borrowed fold;
- checked arithmetic status;
- exact cleanup and host result ownership;
- typed/canonical host extraction with no inactive/padding-byte observation;
- only `print_int`, `print_bool`, or `print_static_utf8_literal`.

### Evidence bundle

- source/Cat/LIR/interpreter/JIT equality;
- direct and managed ownership traces;
- forced element/folder failure cleanup;
- pre-entry versus post-entry fold ownership tests;
- optimizer audit replay or re-audit;
- host result marshalling tests with poisoned internal padding and no raw-buffer equality;
- exact commit/toolchain/target/runtime-ABI/threading/features manifest;
- accurate unsupported-feature list.

Passing this gate does **not** claim fixed-constructor theories, recursive `List`, String, Rational, global Lean integration, AOT, MAE, SRE, or LoomLab.

Suggested checkpoints:

```text
language-compiler-v032-vector-fold
language-compiler-v032-finite-avs
language-compiler-v032-core-public-preview
```

---

# Part VII — Wave 3A: Linear-Tail Recursive AVSs

## 23. W3-ID — Recursive declaration identity

### Tasks

1. Normalize mutual recursive declarations as ordered groups.
2. Use group key plus member ordinal.
3. Reject post-hoc circular key repair.
4. Reuse the shared identity core.
5. Publish one canonical `RecursiveSchemaIdentity` (exact name may vary) for
   every supported recursive AVS, independent of physical representation.
6. Canonically retain recursive group/member identity, constructor identities,
   constructor polynomial/schema, exact recursive positions, parameter
   substitution, supported polarity/guardedness, recursor/eliminator authority,
   and the relationship between the AVS and its elimination schema.
7. For `List<A>`, preserve the semantic equation equivalent to
   `F(X) = Unit + Product(A, X)`; never reduce List identity to an opaque node
   layout.

---

## 24. W3-LIST-REP — Single-recursive-tail representation

**Sub-spec:** `RECURSIVE_VALUE_REPRESENTATION_SPEC.md`

### Tasks

1. Support a linear-tail profile sufficient for `List<A>`.
2. Define compiler-selected indirection and descriptor identity.
3. Implement the guarded greatest-fixed-point capability solver against the interface/rejection policy frozen in W1-UL.
4. Reject unsupported negative, polymorphic-recursive, opaque, or nonmonotone equations.
5. Distinguish borrowed and consuming constructor elimination.
6. Require semantic uniqueness for destructive extraction.
7. Synthesize iterative, allocation-free tail drop in LIR.
8. Implement tail-ownership rotation: transfer the recursive-tail obligation into loop state before destroying the current node, with no compensating retain/release pair.
9. Ensure current-node drop logic cannot subsequently traverse/release the transferred tail; physical nulling is optional sanitizer behavior, not the proof.
10. Stop destruction when a shared tail remains live.
11. Drop one million elements without native stack growth.
12. Test capability equations, affine/linear elements, unauthorized sharing, zero-extra-RC tail rotation, and sanitizer/non-sanitizer equivalence.
13. Generate or expose canonical List recursor/fold authority from the recursive
    schema even though generic fixed-constructor recursion schemes remain
    deferred.

### Exit gate

- `List<A>` capability, compilation, execution, and destruction are stack-safe and deterministic;
- `List<A>`, `Nil`, and `Cons` retain canonical recursive-schema and constructor
  identity independently of indirection, RC, layout, and iterative drop glue;
- the recursive GFP solver accepts only the approved guarded monotone fragment;
- no arbitrary branching-tree worklist promise is made.

---

# Part VIII — Wave 3B: Recursive Core Stdlib and Branching Decision Gate

## 25. W3-LIST-LIB — Recursive core library

Implement selected Pure-Loom operations with exact usage/failure semantics:

- map/filter;
- borrowed and consuming folds where specified;
- append/reverse;
- length/head/tail;
- stack-safe destruction tests;
- recovered examples and fixtures translated to current syntax.

These are library morphisms, not dedicated CatGraph or LIR opcode families.
Their definitions remain recognizable by stable semantic identity so later
evidence-authorized recursion-scheme and fusion optimizations can match them.

## 26. W3-BRANCH — Branching recursive AVSs decision gate

Branching recursive AVSs remain `DEFERRED` until `BRANCHING_RECURSIVE_DESTRUCTION_SPEC.md` supplies a no-fail stack-safe strategy.

Potential accepted strategies:

- certified pointer reversal;
- pre-reserved scratch storage;
- certified bounded depth;
- explicitly specified emergency allocation/failure policy.

A potentially allocating worklist with unspecified failure behavior is rejected.

Suggested checkpoint:

```text
language-compiler-v032-linear-tail-recursive-avs
```

---

# Part IX — Wave 4: Global MasterGraph Bridge and Controlled Lean Import

## 27. W4-MG-BRIDGE — Global MasterGraph/compiler resolution

**Sub-spec:** `MASTERGRAPH_COMPILER_BRIDGE_SPEC.md`

### Preconditions

- MG1–MG4 and identity core are in the unified workspace;
- Wave-2 program-local identities use the same canonical substrate;
- Wave-1 audit chain is stable;
- no physical data can enter MasterGraph.

### Tasks

1. Build `CompilationSemanticContext` from:
   - one immutable snapshot;
   - support overlays;
   - resolution policy;
   - program-local overlay.
2. Map stable keys to compilation-local IDs.
3. Implement deterministic static model/operation resolution.
4. Implement explicit dynamic dictionary materialization.
5. Preserve specialization/authorization/artifact identity separation.
6. Ensure static evidence erases before callable materialization.
7. Fail closed on ambiguity, unsupported execution, or insufficient evidence.
8. Prove no representation, ownership, LIR, target, or backend identity enters MasterGraph.
9. Distinguish policy changes that alter only eligibility/authorization from policy changes that select a different model/operation.
10. Integrate named `Eq`, `Ord`, `Monoid`, `Functor`, `Category`, and
    `NaturalTransformation` theory/model/evidence authority without treating
    their operations as universal machine primitives.
11. Preserve the distinction among proposition/law, evidence, theory, model,
    selected operation, and optimizer transformation. No historical algebraic
    law becomes an unconditional rewrite rule.

### Exit gate

- one real source program obtains operation authority from MasterGraph;
- support-policy changes never alter declaration/content identity;
- if policy changes select a different model, operation, decision procedure, or semantic failure/effect specialization, the `SemanticSpecializationKey` changes deterministically.

---

## 28. W4-LI1 — Lossless Lean normalized IR

**Sub-spec:** `LEAN_IMPORT_IMPLEMENTATION_SPEC.md`

### Tasks

1. Establish the offline importer boundary at `tools/lean_semantic_import/`; ordinary `loomc` has no live Lean/Mathlib/process dependency.
2. Pin exact Lean version, package/Mathlib revision, exporter/importer protocol, normalization contract, extraction-policy version, transaction-validator version, and fixture environment.
3. Implement structured names, universes, binders, declaration kinds, transparency, execution status, instance metadata, groups, dependencies, quotient primitives, and normalized fingerprints.
4. Round-trip and tamper-test `LeanNormalizedDeclarationV1`.
5. Preserve unsupported constructs losslessly with explicit dispositions.
6. Require exactly one closed universe substitution for every declared universe binder in canonical order for executable instantiation.
7. Test that omitted, duplicate, reordered, unresolved, or physically inferred substitutions fail closed.
8. Explicitly prove runtime erasure does not collapse imported universe identity to a blanket synthetic `Level_0`.
9. Do not generate Loom source as the normative import route.
10. Ensure the compiler consumes validated MasterGraph snapshots/records through the bridge rather than raw normalized Lean bundles.

---

## 29. W4-LI2–LI5 — Controlled extraction sequence

```text
LI2  controlled universe-polymorphic Semigroup fixture
LI3  controlled Monoid fixture with extension/coherence
LI4  real pinned Mathlib Semigroup
LI5  real pinned Mathlib Monoid
```

Every step requires:

- field-total extraction;
- atomic MasterGraph transaction;
- exact provenance;
- explicit `Executable` / `SemanticOnly` / `Unsupported` status;
- no `Prop` to `Bool` collapse;
- no global implicit model choice from Lean instance search.

### Exit gate

- controlled fixtures and real pinned declarations round-trip;
- compiler resolution consumes imported semantic identities through the bridge;
- unsupported dependent, quotient, and inductive constructs fail closed without loss.

Suggested checkpoints:

```text
language-compiler-v032-mastergraph-bridge
language-compiler-v032-lean-controlled-import
```

---

## 30. W4-CONF — Profile conformance automation

**Sub-spec:** `LANGUAGE_COMPILER_CONFORMANCE_PLAN.md`

### Tasks

1. Turn the live requirement/profile/conformance matrices into automated checks where practical.
2. Define profile-specific positive, negative, differential, stress, and architecture-guard suites.
3. Generate deterministic evidence manifests from pinned commits, toolchains, targets, runtime ABI, primitive semantics, and feature flags.
4. Add architecture guards for every public typestate and backend entry.
5. Generate public current-status documentation from pinned evidence rather than hand-maintained claims.
6. Distinguish language/compiler readiness from MAE, SRE, and LoomLab readiness.

### Exit gate

- every enabled profile has one complete reproducible manifest;
- no public document can silently claim a missing feature;
- a clean checkout reproduces the evidence and failure classifications.

---

# Part X — Wave 5: Core Library and Runtime Surface

## 31. W5-RT — Expanded runtime and FFI surface

**Sub-spec:** `RUNTIME_FFI_SPEC.md`

### Preconditions

- W0-RT0 baseline runtime ABI is frozen and used by Waves 1–2.
- Changes are classified as additive-compatible or breaking runtime-ABI revisions.

### Tasks

1. Re-inventory runtime symbols and callers against the W0-RT0 manifest.
2. Extend or version `RuntimeAbiIdentity`; do not redefine the baseline silently.
3. Add String/Char, files, environment, external encodings, and expanded FFI operations.
4. Preserve recoverable-status versus witnessed-fatal-terminal separation.
5. Specify ownership, borrow lifetime, effects, failure, thread/reentrancy, and encoding for each added FFI declaration.
6. Specify raw-byte observability: marshalling/serialization/FFI that exports representation bytes omits or canonically initializes every nonsemantic byte.
7. Define a conditional addressable noescape interior-borrow fast path; never promise a physical register, and reject raw interior pointers across FFI lacking explicit noescape/lifetime authority.
8. Remove or quarantine uncontracted historical helpers.
9. Preserve exact host result ownership and artifact RAII.
10. Keep runtime a microkernel rather than a second language runtime.
11. Differentially test old and new ABI versions where compatibility is claimed.

---

## 32. W5-STRING — Managed UTF-8 String

**Sub-spec:** `STRING_UNICODE_FFI_SPEC.md`

### Required contract

- immutable valid UTF-8;
- `Char` is one valid Unicode scalar value with its own semantic identity, not
  a byte, UTF-16 code unit, or one-character String alias;
- pointer-plus-length or equivalent descriptor;
- no implicit NUL termination;
- no implicit Unicode normalization;
- byte equality default;
- explicit scalar/normalization operations;
- exact ownership and status behavior;
- external bytes validated before publication.

### Exit gate

- preview-only console helpers are either implemented through String or clearly retained as a separate compatibility profile;
- no raw `const char*` is the normative String ABI.

---

## 33. W5-RAT — Exact Rational

**Sub-spec:** `RATIONAL_NUMERIC_SPEC.md`

### Required contract

```text
Rational64:
    numerator: Int
    denominator: positive Int
    gcd-normalized
    zero = 0/1
```

### Tasks

1. Implement canonical construction and checked normalization.
2. Define add/sub/mul/div/comparison with exact overflow and zero-denominator behavior.
3. Keep Rational distinct from later BigInt rational and continued-fraction Real.
4. Add evaluator/interpreter/JIT differential tests.
5. Add Eq/Ord/Show/Parse models after String is available.

### Exit gate

- Rational is a real source-to-JIT feature rather than lexical or documentation-only support.

---

# Part XI — Wave 6: Portable Native AOT

## 34. W6-AOT — Portable native artifact path

**Sub-spec:** `AOT_BACKEND_CONTRACT.md`

### Tasks

1. Consume only `BackendLegalLirModule`.
2. Emit deterministic COFF/object artifacts for the first target profile.
3. Link the exact runtime ABI manifest.
4. Preserve status, cleanup, ownership, descriptors, and static data.
5. Reject silent JIT fallback.
6. Differential-test against interpreter and JIT.
7. Port historical AOT algorithms only after current authority review.
8. Consume the same primitive registry and semantic identities as interpreter
   and JIT. Primitive restoration cannot create a separate AOT semantic
   universe.

### Exit gate

- standalone binaries match interpreter/JIT semantics and normalized cleanup traces;
- unsupported targets fail explicitly.

---

# Part XII — Wave 7: Extended Semantics, Recursive Forms, Numerics, and Physical Optimizations

## 35. W7-FCON — Fixed-constructor parameters and theories

**Sub-spec:** `FIXED_CONSTRUCTOR_PARAMETER_SPEC.md`

Implement declared fixed-arity constructor parameters, saturation,
specialization identity, and `Functor1`/`Foldable1`/`Monad1` only after the
public preview. Reconcile them explicitly with MasterGraph’s first-order
boundary. Do not infer these theories from syntactic shape.

On that authority, restore `cata`, `ana`, `hylo`, `para`, and `apo` as
first-class Pure-Loom/library morphisms with exact models and optional certified
optimizer recognition. Do not introduce five dedicated CatGraph/LIR opcode
families. `hylo` recognition may fuse `cata algebra ∘ ana coalgebra` only when
semantic, effect, failure, resource, usage, and evidence checks authorize it.

## 36. W7-BRANCH — Branching recursive destruction

**Sub-spec:** `BRANCHING_RECURSIVE_DESTRUCTION_SPEC.md`

Enable branching recursive AVSs only after a no-fail stack-safe strategy and complete resource policy pass review.

## 37. W7-REAL — Continued-fraction approximate Real

**Sub-spec:** `CONTINUED_FRACTION_REAL_SPEC.md`

Fix:

- finite/stream representation;
- productive Gosper transforms;
- approximation requests;
- interval/error evidence;
- finite-precision equality/order limits;
- convergence/resource statuses;
- optimizer authority.

No `f64` placeholder is accepted.

## 38. W7-BODY — Backend-legal body sharing

**Sub-spec:** `BACKEND_LEGAL_CODE_SHARING_SPEC.md`

Begin only after profiling demonstrates material code-size pressure. Machine bodies may be shared only after backend-legal equivalence of ABI, represented operations, effects/status, ownership/drop descriptors, helper/static-data assumptions, and runtime policy. Semantic specializations remain distinct.

## 39. W7-REGION — Optional ephemeral construction regions

**Sub-spec:** `EPHEMERAL_CONSTRUCTION_REGION_SPEC.md`

A nursery/region must prove exact rollback, finalization of managed/external resources, adoption, pointer stability, escape prohibition, and resource-failure equivalence. Until then, `Raw -> Initializing -> Published` remains normative.

## 40. W7-NEVER — Never and unreachable control flow

**Sub-spec:** `NEVER_VALUE_SPACE_AND_CFG_SPEC.md`

Implement the uninhabited initial object, elimination, unreachable validation, and no-runtime-representation contract if not completed earlier.

## 40.1 Deferred semantic profiles and research consumers

Typed metaprogramming remains outside the critical path. A future profile must
separately specify typed/reified syntax or `Code<A>`, phase separation,
hygienic binding identity, quotation, splicing, compile-time evaluation,
resource/termination limits, provenance, and validation before generated code
enters BoundGraph/CatGraph. Recursive AVSs may represent syntax and recursion
schemes may traverse it, but recursion schemes are not themselves a
metaprogramming system.

A future SIMD/vectorization profile must separate portable semantic operation,
target capability, lane representation, specified scalar fallback, backend
lowering, and certified vectorization. Historical `i32x4`/`i64x2` spellings do
not make `i32` a Loom numeric foundation.

Greedoid, Antimatroid, Matroid, PartitionMatroid, MAE, SRE, and LoomLab remain
research/domain-library consumers. Ordinary compilation has no dependency on
them.

---

# Part XIII — Release and Review Gates

## 41. Checkpoint tags

Suggested immutable checkpoints:

```text
language-compiler-v032-baseline
language-compiler-v032-primitive-semantics
language-compiler-v032-wave1-audited-target-optimizer
language-compiler-v032-vector-fold
language-compiler-v032-finite-avs
language-compiler-v032-core-public-preview
language-compiler-v032-linear-tail-recursive-avs
language-compiler-v032-mastergraph-bridge
language-compiler-v032-lean-controlled-import
language-compiler-v032-core-library-runtime
language-compiler-v032-aot
```

A tag is created only after its conformance manifest is committed.

## 42. Definition of done for a work package

A package is done only when:

1. sub-spec approved;
2. target links explicit;
3. positive tests pass;
4. malformed/negative tests pass;
5. phase bypass impossible through production APIs;
6. canonical interpreter supports its LIR;
7. JIT differential passes where executable;
8. failure and cleanup paths tested;
9. deterministic output demonstrated;
10. historical-source disposition recorded;
11. docs/profile/digest/change/conformance matrices updated;
12. every changed requirement evidence row revalidated against its current digest;
13. worktree clean and commit series reviewable.

## 43. Global stop/review conditions

Pause and return to specification when:

- a pass cannot state a closed invariant set;
- semantic identity requires physical data;
- ordinary compilation requires SRE/MAE;
- a generic parameter survives executable MonoCat;
- proof evidence leaks into runtime representation;
- an optimizer wants stale audit summaries;
- a loop or recursive drop cannot state exact transfer/failure behavior;
- an FFI operation lacks ownership/status semantics;
- historical code requires bypassing validators;
- two worktrees contain unresolved authoritative fixes;
- branching drop requires an unspecified allocation during destruction;
- a pre-audit rewrite wants to drop/duplicate/reorder/evaluate executable subterms;
- a path-conditioned optimizer fact could escape its structural region;
- a recursive specialization placeholder could escape before group publication;
- a nested borrow loses its ultimate lifetime-owning root;
- a raw-byte boundary would expose nonsemantic padding/inactive storage without canonical marshalling;
- a reachable bare `Unreachable` could bypass a live relevant/linear obligation;
- target signing lacks one exact runtime ABI/threading identity;
- `StatusResult` or another host-status wrapper is treated as an undeclared Loom value space;
- a callable field lacks a conservative protocol-level usage contract;
- a differing-root borrow join would require silently choosing one predecessor;
- fold failure discharge can itself fail without an explicit recovery-state contract;
- a pre-audit change preserves subterm order but changes cleanup, publication, lifetime, resource, failure, or divergence scope;
- a JIT host result could expose inactive/padding bytes;
- a declared universe binder lacks exactly one closed canonical-order substitution.

---

# Part XIV — Questions for the Next Codex Review

## 44. Required review questions

1. Which exact compiler HEAD should be the integration base, and which unique commits must be ported from all other lines?
2. Can MG1–MG4 be merged/cherry-picked cleanly, or is a source-preserving port safer?
3. Which MG APIs should form the shared identity core without pulling global resolution into Wave 2?
4. What current primitive tests assume wrapping arithmetic, and what compatibility migration is needed for checked defaults?
5. Is any current production optimizer path still reachable before audits or target signing?
6. Which current helpers remain in monomorphization versus moving later after callable topology is authoritative?
7. What exact data must `CallableProtocolId` carry?
8. Can current effect summaries be decomposed cleanly into effect, failure, and resource records?
9. Which existing tests rely on RC timing being treated as observable?
10. How should semantic `CaseRegion` identities map to CFG dominance proofs without leaking `BlockId` upstream?
11. Which current TCO/Iterate paths need semantic backedge plans and derived physical plans?
12. What current vector element profiles can support the managed-element public crucible?
13. Is `fold_left_borrowed` the smallest exact fold contract for the current vector substrate?
14. Where should stored discriminant maps live so interpreter, validator, JIT, and AOT share one authority?
15. Can List drop be implemented with existing LIR operations, or is one new RC/deallocation primitive required?
16. Which recovered Lean parser components can populate `LeanNormalizedDeclarationV1` without reviving source generation?
17. Are String/Rational correctly sequenced after controlled Lean integration, or should any design work move earlier?
18. Which requirements remain overengineered for the public preview?

---

# Part XV — Copy-Paste Codex Review Prompt

## 45. Read-only adversarial review request

```text
LOOM TARGET v0.3.2 / ROADMAP v0.2.2 — READ-ONLY ARCHITECTURAL REVIEW

Review the canonical draft files:

1. docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md
2. docs/roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.2.2.md
3. docs/spec/LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.2.tsv
4. docs/spec/LOOM_TARGET_REQUIREMENT_DIGESTS_v0.3.2.tsv
5. docs/audits/LOOM_REQUIREMENT_CHANGE_MANIFEST_v0.3.1_to_v0.3.2.tsv

Inspect the actual current Git/worktree and source state under:

C:\Users\gregg\Loom-release-repair
C:\Users\gregg\Loom-semantic
C:\Users\gregg\Loom-compiler
C:\Users\gregg\Loom-publication
C:\Users\gregg\Loom-public-export
C:\Users\gregg\Loom-historical-recovery
C:\Users\gregg\Bertram-R0\extracted

Do not modify code, documents, branches, or worktrees.

Controlling context:

- The target excludes MAE, SRE, and LoomLab.
- CatGraph is Target-Independent Categorical Program Semantics.
- MasterGraph is the broader target-independent mathematical knowledge substrate.
- RepresentationClassifier is Target-Bound Physical Realization and is not SRE.
- Loom-release-repair is the audited executable authority; Loom-semantic is the audited Semantic Kernel/MG authority until the census finds newer evidence.
- The integration workspace should contain both authorities while preserving their architectural separation.
- Historical completed features are real historical evidence but are not directly restorable authority.
- Semantic signature derivation, CallableMaterialization, EffectAudit, and UsageLinearityAudit are mandatory.
- The main optimizer runs after audits and target signing.
- Candidates must replay or rerun affected audits.
- Primitive identities distinguish checked, wrapping, and saturating arithmetic.
- Semantic specialization, authorization provenance, and artifact identity are distinct.
- The first preview uses rank-1 generics and fold_left_borrowed; fixed-constructor parameters are deferred.
- Wave 3 begins with linear-tail recursive AVSs only.
- Pre-audit canonicalization is subterm/order preserving; dropping, duplication, constant evaluation, and case/projection elimination wait for audited optimization.
- Path-conditioned optimization authority is structural-region scoped and cannot contaminate parent/sibling regions.
- Recursive generic specializations use atomic group reservation/expansion/publication.
- Nested field borrows retain the ultimate lifetime-owning root.
- Folder failure owns/discharges its consumed accumulator; the fold driver never double-cleans it.
- Lean import is offline semantic extraction (`tools/lean_semantic_import/`); ordinary `loomc` consumes validated MasterGraph authority.
- Universe erasure is not blanket `Level_0` grounding.
- Inactive/padding bytes are nonsemantic and must not leak across raw-byte-observable boundaries.
- Tail-recursive destruction rotates ownership without requiring physical tail nulling.
- Bare reachable `Unreachable` cannot bypass relevant/linear obligations.

Produce:

TARGET_V0_3_CODEX_ARCHITECTURE_REVIEW.md
ROADMAP_V0_2_CODEX_EXECUTION_REVIEW.md
CODEX_PROPOSED_SPEC_REVISIONS_v2.md
CODEX_DEPENDENCY_AND_RISK_MATRIX_v2.tsv

For each proposed revision state:

- exact target/roadmap section;
- source/test/Git evidence;
- problem;
- proposed correction;
- impact category;
- risk if accepted;
- risk if rejected;
- confidence.

Be adversarial. Explicitly evaluate:

1. integration and history strategy;
2. shared identity-core extraction;
3. primitive semantic migration;
4. phase order and optimizer reachability;
5. callable topology versus helper generation;
6. effect/failure/resource separation;
7. recursive capability greatest-fixed-point rules;
8. semantic-to-physical loop backedges;
9. rank-1 generic and finite-AVS vertical;
10. direct and managed Vector fold crucibles;
11. fatal versus recoverable boundaries;
12. linear-tail drop feasibility;
13. MasterGraph bridge and LI1–LI5 placement;
14. requirements that remain overengineered or incomplete.

Distinguish current fact, target requirement, historical evidence, inference, and open design question.

Stop after review artifacts. Do not implement changes.
```

---

## 46. Final sequencing rule

Do not begin by porting the recovered broad stdlib, parser, AOT backend, MAE, or SRE.

Begin by unifying the executable compiler and isolated MG1–MG4 semantic crate in one workspace, reconciling primitive semantics, and enforcing this chain:

```text
canonical semantic identity
    -> exact primitive semantics
    -> semantic signatures
    -> callable topology
    -> semantic effects / failure / resources
    -> usage and linearity
    -> target signing
    -> certified optimization with audit replay
    -> target-bound representation and ownership
```

Only then redevelop rank-1 generics, finite AVSs, Vector fold, and recovered language features.
