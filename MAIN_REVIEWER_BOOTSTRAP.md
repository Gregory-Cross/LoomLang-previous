# MAIN_REVIEWER_BOOTSTRAP: Loom Compiler Redevelopment Cold-Start Reviewer Packet

> **Role & Purpose:** This packet is a cold-start, evidence-backed bootstrap package for a new, independent adversarial reviewer conversation on the Loom compiler redevelopment. It establishes the exact current authority, source state, frozen predecessors, active review checkpoint, open defects, and strict boundaries of what must **not** be reopened or authorized.
>
> **Repository:** `C:\Users\gregg\Loom-release-repair`  
> **Active Branch:** `codex/w1-cm-t-r2`  
> **Committed HEAD:** `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16` (`Bound private candidate peak reservation and stack fixtures`)  
> **Base Frozen Tag:** `loom-v0.3.2-ul-cm-i2b-d` at commit `e330ae2e28f7c79ee0d11447f7eb4f3ebaae15a7`  
> **Active Lane:** `UL-CM-I2-P-A / R1` (Private CallableTopology V5 production-shaped candidate authority & resource proof)  
> **Protected `src/lib.rs` SHA-256:** `AE719ADF3F05473EFF7D882D9AAC082C89E8ED2BF91AB3AFE94758E45DCA2802`  

---

## Quick Navigation

1. [Architectural Overview & Core Answers](#1-architectural-overview--core-answers)
2. [Project-Wide Authority Hierarchy](#2-project-wide-authority-hierarchy)
3. [Project-Wide Frozen Invariants](#3-project-wide-frozen-invariants)
4. [Authority and Freeze Ledger](#4-authority-and-freeze-ledger)
5. [Review-History Compression](#5-review-history-compression)
6. [Audit of the Current Pipeline in Source](#6-audit-of-the-current-pipeline-in-source)
7. [Broader Compiler Roadmap & Wave Status](#7-broader-compiler-roadmap--wave-status)
8. [Adversarial Review Protocol & Hazard Register](#8-adversarial-review-protocol--hazard-register)
9. [Exact Active Checkpoint (Git & Source Audit)](#9-exact-active-checkpoint-git--source-audit)
10. [Deep Summary of the CURRENT Issue (UL-CM-I2-P-A / R1)](#10-deep-summary-of-the-current-issue-ul-cm-i2-p-a--r1)
11. [Strict "Do Not Reopen / Do Not Authorize" Register](#11-strict-do-not-reopen--do-not-authorize-register)
12. [Subsystem Source & Authority Map](#12-subsystem-source--authority-map)
13. [Validation Provenance & Verification Evidence](#13-validation-provenance--verification-evidence)
14. [Unresolved-Risk Register](#14-unresolved-risk-register)
15. [What the Old Reviewer Learned the Hard Way](#15-what-the-old-reviewer-learned-the-hard-way)

---

## 1. Architectural Overview & Core Answers

This section directly answers the ten foundational cold-start questions without ambiguity.

### 1. What is Loom architecturally?
Loom is a strictly typed, pure-first, target-independent programming language and compiler rooted in categorical semantics and algebraic theories. Programs originate as point-free structural categorical morphisms (`CatGraph`), specialized into concrete monomorphic value spaces (`MonoCat`), type-annotated with exact semantic signatures (`SemanticallyTypedMonoCatProgram`), and subjected to a mandatory multi-dimensional semantic audit chain (`CallableMaterialization`, `EffectAudit`, `UsageLinearityAudit`) before any target binding, layout, or backend optimization may occur. Meaning is strictly decoupled from physical representation.

### 2. What is the intended compiler pipeline?
The canonical target pipeline defined by [TARGET-PIPE-001 through TARGET-PIPE-018](file:///c:/Users/gregg/Loom-release-repair/docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md#L1336-L1530) is:
```text
SurfaceGraph
  -> BoundGraph (lexical scope, stable bound IDs; NO post-bound name lookup)
  -> CatGraph (target-independent categorical semantics)
  -> MonoCat (value-space & model specialization)
  -> EvidenceErasedMonoCat (static evidence erased/validated)
  -> SemanticallyTypedMonoCat (exact concrete semantic signatures)
  -> CallableMaterialization (authoritative callable topology & protocol requirements)
  -> EffectAudit (operational effects, failure/totality, resource observation)
  -> UsageLinearityAudit (duplication, discard, borrow scopes/roots, linear obligations)
  -> TargetSigning (binding to selected target, ABI, & primitive identities)
  -> CertifiedCategoricalOptimizer (e-graph rewrites preserving audit certificates)
  -> RepresentationClassification (physical component trees, product/coproduct layout)
  -> OwnershipElaboration (physical ownership atoms, cleanup plans, loop backedges)
  -> SSALowering (atomic CFG construction, switch/tree dispatch)
  -> ValidatedLIR (dominance, CFG reachability, single assignment, usage obligations)
  -> BackendLegalLIR (storage legalization, cleanup validation, fatal terminals)
  -> Native JIT / AOT (machine code generation & standalone object linking)
```

### 3. What has already been implemented and frozen?
* **Wave 0 Baseline:** MasterGraph source baseline (`w0-source/mastergraph-mg4-79548b4`), Release repair baseline (`w0-baseline/release-repair-69f15d6`), Primitive semantics inventory (`W0-D`), Runtime ABI identity (`W0-RT0`), Authority installation (`v0.3.2`).
* **Wave 1 Semantic Signatures (W1-SIG):** Sealed typed module with concrete signatures.
* **Wave 1 Callable Materialization Traversal (W1-CM-T):** Topology V4 publication, recursion SCCs, protocol references (`loom-v0.3.2-w1-cm-t-r2` at `668da15`).
* **Wave 1 EffectAudit (EA-1 through EA-4):** Complete operational audit chain (EA-1, EA-2, EA-3A, EA-3B V2, EA-3C R1, EA-3D, EA-3E, EA-3P, EA-4) frozen at `loom-v0.3.2-ea4` (`2639184`).
* **UsageLinearity / CM Handoff Predecessors:**
  * UsageLinearity Umbrella Contracts C1 & C2 (`42b14b1`).
  * UL-CM Handoff Contract (`65a1560`).
  * UL-CM-I1 Usage Authority Substrate (`566a4a5`).
  * UL-CM-I2A Source Declaration Authority (`e28b9d1`).
  * UL-CM-I2B-A Occurrence Origin Replay (`348a084`, tag `loom-v0.3.2-ul-cm-i2b-a`).
  * UL-CM-I2B-B Subject Requirements (`a443389`, tag `loom-v0.3.2-ul-cm-i2b-b`).
  * UL-CM-I2B-C-R1 Candidate Protocol Meets (`ea3071d`, tag `loom-v0.3.2-ul-cm-i2b-c`).
  * UL-CM-I2B-D Prospective CallableTopology V5 & SCCs (`e330ae2`, tag `loom-v0.3.2-ul-cm-i2b-d`).
  * UL-CM-I2-P / I3-CUTOVER Umbrella Contracts C1 (`ed36b97`) & C2 (`0aa0e07`, `26ae53f`).
  * UL-CM-I2-P-A Witness & Candidate Contract C1 (`82cc23e`).

### 4. What work is current, private, production, deferred, or research-only?
* **Production:** Pipeline runs from source to `EffectAuditedCompilation` via `CallableTopology` V4 and stops dead at `UsageLinearityAuditUnavailable`.
* **Private Implementation:** `CallableTopology` V5 candidate lane (`src/compiler/callable_materialization/usage_linearity_handoff_v5/`), entirely marked `#![allow(dead_code)]` with no production entry point.
* **Current Active Review:** `UL-CM-I2-P-A-R1` (private candidate hardening, neutral observation instrumentation, predecessor admission bounding, and transaction-local resource accounting).
* **Deferred:** UsageLinearityAudit implementation; I3 cutover; TargetSigning; Certified Optimizer production integration; Representation Classifier production integration; SSA Lowerer production integration; AOT compilation (`aot_backend.rs` explicitly returns `HistoricalRecoveryRequired`); recursive AVS greatest-fixed-point solvers (Wave 3); Lean live import bridge (Wave 4); BigInt arbitrary precision (Wave 7).
* **Research-Only / Excluded:** MAE (Mathematical Architecture Evolution), SRE (Structural Relation Engine), and LoomLab experimentation and promotion contracts. These are explicitly excluded from the language/compiler target spec.

### 5. What exact contracts and implementation checkpoints are immutable predecessors?
The predecessors that must **not** be redesigned or altered during the current review are:
1. `UL-CM-I1` (`566a4a5`): Six identity domains, origin kinds, usage authority substrate.
2. `UL-CM-I2A` (`e28b9d1`): Target-independent declaration lineage, compilation units, binding scopes.
3. `UL-CM-I2B-A` (`348a084`): Occurrence-proven origin replay, candidate order authorities.
4. `UL-CM-I2B-B` (`a443389`, `f581032`): Subject requirements derivation, ordinary invocation declaration roles.
5. `UL-CM-I2B-C-R1` (`ea3071d`): Canonical candidate and protocol meets, NoCommonProtocol preservation.
6. `UL-CM-I2B-D-R3` (`e330ae2`): Prospective CallableTopology V5, Tarjan condensation, SCC authority.
7. `UL-CM-I2-P / I3-CUTOVER C1 & C2` (`ed36b97`, `0aa0e07`, `26ae53f`): Exact/behavior witness split, aggregate vs local EffectAudit identities, atomic single-phase cutover rules.
8. `UL-CM-I2-P-A Contract C1` (`82cc23e`): Single-owner partition, move-only commit, six I2-P-A stable identity domains, 16 resource meters.

### 6. What is the exact current uncommitted/committed source state?
* **Committed HEAD:** `4fcd3e1` on branch `codex/w1-cm-t-r2` (ahead of `loom-private/codex/w1-cm-t-r2` by 10 commits).
* **Worktree:** Dirty. 8 modified tracked files, 2 untracked files (`authority_observation.rs` and `USAGE_LINEARITY_CM_I2_P_A_R1_IMPLEMENTATION_REVIEW_INPUT.md`).
* **Protected File:** `src/lib.rs` SHA-256 is `AE719ADF3F05473EFF7D882D9AAC082C89E8ED2BF91AB3AFE94758E45DCA2802` (verified unchanged).

### 7. What was the most recent adversarial review outcome?
The initial implementation of `UL-CM-I2-P-A` at commit `0a7155f` was **REJECTED FOR FREEZE** by the adversarial review recorded in [USAGE_LINEARITY_CM_I2_P_A_IMPLEMENTATION_REVIEW_INPUT.md](file:///c:/Users/gregg/Loom-release-repair/docs/audits/USAGE_LINEARITY_CM_I2_P_A_IMPLEMENTATION_REVIEW_INPUT.md) (commit `4347891`).
**Fatal defect:** Substantial frozen predecessor derivation/reconstruction work occurred before the I2-P-A resource meter was active; readiness accounting relied on post-hoc estimations of selected retained frames; limits did not prove work was bounded *before* execution; whole-table scans existed; and independent reconstruction lacked required verification gates. A bounded repair cycle (`R1`) was authorized under strict nonsemantic instrumentation rules.

### 8. What concrete defects, if any, remain open right now?
In the current uncommitted working tree:
1. **[BLOCKER] Unobserved Canonical Byte Comparisons:** In [i2b_prospective_topology.rs:L2769-2771](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs#L2769-L2771), `direct_protocol_ref_observed` performs a direct slice comparison `reference.semantic.canonical_bytes() != semantic.canonical_bytes()` via `!=` without passing through `authority_observer.compare_bytes`.
2. **[BLOCKER] Implicit Canonical-Buffer Clones:** In [i2b_prospective_topology.rs:L2774](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs#L2774), `direct_protocol_ref_observed` returns `Ok(reference.clone())` which clones `TopologyBoundCallableProtocolRefV5` (containing two owned canonical buffers) without observation. Similarly, line [L2867](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs#L2867) executes `shadow.owners.get(&target)...clone()` on `StableSourceOwnerIdentityV1` without observation.
3. **[BLOCKER] Uncommitted State:** Bounded R1 repair code is uncommitted and untracked. No freeze can be authorized until source defects are resolved, committed, and clean.

### 9. What is the next legally authorized checkpoint?
Once the current uncommitted R1 source defects are resolved and verified:
1. Adversarial verdict on `UL-CM-I2-P-A-R1`.
2. Upon approval, commit and tag freeze of `UL-CM-I2-P-A-R1`.
3. The next planned checkpoint under [USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md](file:///c:/Users/gregg/Loom-release-repair/docs/compiler/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md#L1043) is **`I3-A`** (private EffectAudit V5 predecessor adapter and EA-3B V3 source/SCC authority).

### 10. What must the reviewer explicitly NOT reopen or authorize?
* **DO NOT REOPEN:** Frozen I1/I2A/I2B-A/B/C/D semantics; exact vs behavior witness split; C2 aggregate vs local EffectAudit identity separation; I2-P-A single-owner transaction partition; move-only commit model; V4 production topology; `UsageLinearityAuditUnavailable` stop condition.
* **DO NOT AUTHORIZE:** Production `CallableTopology` V5 publication; EffectAudit predecessor migration (`I3-A` through `I3-E`); `UsageLinearityAudit` implementation; TargetSigning; Categorical Optimizer; Representation Classification; SSALowering; LIR/Backend/JIT/AOT production exposure.

---

## 2. Project-Wide Authority Hierarchy

The project operates under a strict legal hierarchy of authority specified in [TARGET-AUTH-001](file:///c:/Users/gregg/Loom-release-repair/docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md#L143-L153). When documents or sources disagree, the order of authority is:

1. **Loom Semantic Charter & Semantic Kernel Normative Requirements** (`docs/compiler/semantic-charter-v1.md`, `semantic-specification-v1.md`).
2. **Loom Language and Compiler Target Specification v0.3.2** (`docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md`).
3. **Current, Commit-Pinned Implementation and Passing Conformance Tests** (enforced by `LANGUAGE_COMPILER_CONFORMANCE_MATRIX.tsv`).
4. **Executable Engineering Sub-Specifications and Frozen Contracts** (`docs/compiler/`, `docs/audits/`).
5. **Historical Specifications and Recovered Source** (design & behavioral evidence only; non-normative).
6. **Research Prose and Notes** (non-normative intent; no authority).

### Authority Conflicts & Resolution Rules
* **Target vs Current Status ([TARGET-AUTH-002](file:///c:/Users/gregg/Loom-release-repair/docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md#L154-L163)):** A requirement is never "implemented" without an exact commit, exact toolchain/feature flags, positive/negative tests, and a conformance entry.
* **Content Identity Invalidation ([TARGET-AUTH-005](file:///c:/Users/gregg/Loom-release-repair/docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md#L190-L200)):** Requirements are identified by `(specification_version, requirement_id, normative_text_sha256)`. If normative text changes, old conformance evidence is immediately invalidated.
* **Stale Document Handling:** If an older roadmap (e.g. `v0.2.2`) or audit text contradicts a frozen contract or target specification, the newer frozen contract controls. For example, older text stating that `I2-P-A` had no compiler warning suppressions was superseded when `#![allow(dead_code)]` was acknowledged and retained for the private non-consumed V5 module.

---

## 3. Project-Wide Frozen Invariants

The following invariants are absolute across the entire compiler redevelopment:

1. **Prohibition on Post-BoundGraph Name Re-Resolution ([TARGET-PIPE-002](file:///c:/Users/gregg/Loom-release-repair/docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md#L1340-L1343)):** Every executable name resolves to a stable `BoundId` at `BoundGraph`. Later phases must never rediscover identity via string, path, or lexical lookups.
2. **Strict Separation of Meaning and Representation ([TARGET-SEM-001](file:///c:/Users/gregg/Loom-release-repair/docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md#L215-L220)):** Physical layout, pointer widths, bitflags, alignment, padding, registers, and storage locations must never enter semantic identities, graph topologies, effect signatures, or usage capabilities.
3. **Canonical Identity Substrate:** Stable identities are domain-separated byte encodings. Fingerprints/digests are lookup hints only. A collision between equal digests and unequal canonical bytes fails closed immediately. Arena IDs, memory addresses, and map iteration orders must never enter canonical identity bytes.
4. **Mandatory Semantic Audits as Real Passes ([TARGET-PIPE-007, 008, 009](file:///c:/Users/gregg/Loom-release-repair/docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md#L1373-L1430)):** `CallableMaterialization`, `EffectAudit`, and `UsageLinearityAudit` are mandatory, proof-bearing, independently testable phases. They cannot be bypassed, stubbed, or combined.
5. **UsageLinearity Production Cutoff:** In production source (`src/compiler/pipeline.rs`), compilation terminates after `EffectAuditedCompilation`. Any call to `lower_to_lir` or backend drivers immediately halts with `CompilerPipelineError::UsageLinearityAuditUnavailable`.
6. **No Floating-Point Foundation ([TARGET-CORE-003](file:///c:/Users/gregg/Loom-release-repair/docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md#L1027-L1032)):** IEEE-754 `f32`/`f64` are prohibited from Loom core value spaces, primitives, and optimizer assumptions. Arithmetic uses checked `Int`, exact reduced `Rational`, and lazy continued-fraction `Real`.
7. **Strict Historical-Recovery Boundaries ([TARGET-AUTH-004](file:///c:/Users/gregg/Loom-release-repair/docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md#L175-L187)):** Recovered code provides algorithms and test fixtures only; it must never reintroduce obsolete semantic models, mutable phase coupling, unchecked representation decisions, or raw backend shortcuts.
8. **Exclusion of Research Systems:** MAE, SRE, and LoomLab discovery/promotion engines are outside the language and compiler target scope. `RepresentationClassifier` is core compiler infrastructure, not SRE.
9. **Move-Only Commit & Transactional Single-Owner Partition:** In prospective callable materialization (`I2-P-A`), all derivation, validation, collision detection, and meter checking occur during construction. `commit_private_candidate` is a pure move operation. Every recoverable failure restores the exact unmutated source program.

---

## 4. Authority and Freeze Ledger

| Phase / Checkpoint | Contract Authority | Implementation Authority | Commit / Tag | Status | Production Authority? | Notes |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| **W0 Baseline** | `LOOM_AUTHORITY_INSTALLATION_v0.3.2.md` | Baseline release repair | `69f15d6` / `loom-v0.3.2-wave0` | **FROZEN** | YES (baseline) | Compiler baseline integration |
| **W1-SIG** | `SEMANTIC_SIGNATURE_W1SIG.md` | `src/compiler/semantic_signature.rs` | `3768751` | **FROZEN** | YES | Sealed semantic typing |
| **W1-CM-T-R2** | `CALLABLE_MATERIALIZATION_W1_CM_T_R2.md` | `src/compiler/callable_materialization.rs` | `668da15` / `loom-v0.3.2-w1-cm-t-r2` | **FROZEN** | YES (V4 Topology) | Publishes V4 `CallableTopology` |
| **EA-1 .. EA-4** | `EFFECT_AUDIT_CONTRACT.md` | `src/compiler/effect_*.rs` | `2639184` / `loom-v0.3.2-ea4` | **FROZEN** | YES (V4-bound) | Complete effect audit pipeline |
| **UL Umbrella** | `USAGE_LINEARITY_CONTRACT_C1/C2.md` | Documentation only | `42b14b1` | **FROZEN** | NO | Eliminates authority cycles |
| **UL-CM Handoff** | `USAGE_LINEARITY_CM_HANDOFF_CONTRACT.md` | `docs/compiler/USAGE_LINEARITY_CM_HANDOFF_*.md` | `65a1560` | **FROZEN** | NO | Handshake between CM and UL |
| **UL-CM-I1** | `USAGE_LINEARITY_CM_HANDOFF_I_CONTRACT.md` | `src/compiler/callable_materialization/usage_linearity_handoff_v5.rs` | `566a4a5` | **FROZEN** | NO (Private) | 6 stable identity domains |
| **UL-CM-I2A** | `USAGE_LINEARITY_CM_I2A_SOURCE_DECLARATION_CONTRACT.md` | `src/pcg/source_identity.rs` | `e28b9d1` | **FROZEN** | NO (Private) | Source declaration authority |
| **UL-CM-I2B-A** | `USAGE_LINEARITY_CM_I2B_A_ORIGIN_REPLAY.md` | `i2b_candidate_origin.rs` | `348a084` / `loom-v0.3.2-ul-cm-i2b-a` | **FROZEN** | NO (Private) | Occurrence origin replay |
| **UL-CM-I2B-B** | `USAGE_LINEARITY_CM_I2B_B_SUBJECT_REQUIREMENTS.md` | `i2b_subject_requirement.rs` | `a443389` / `loom-v0.3.2-ul-cm-i2b-b` | **FROZEN** | NO (Private) | Subject requirements derivation |
| **UL-CM-I2B-C-R1** | `USAGE_LINEARITY_CM_I2B_C_CANDIDATE_PROTOCOL_MEETS.md` | `i2b_candidate_protocol_meet.rs` | `ea3071d` / `loom-v0.3.2-ul-cm-i2b-c` | **FROZEN** | NO (Private) | Candidate/protocol meets |
| **UL-CM-I2B-D C4** | `USAGE_LINEARITY_CM_I2B_D_C4_FREEZE.md` | Contract only | `1ec873e` / `loom-v0.3.2-ul-cm-i2b-d-c4` | **FROZEN** | NO (Private) | Prospective V5 contract |
| **UL-CM-I2B-D-R3** | `USAGE_LINEARITY_CM_I2B_D_PROSPECTIVE_TOPOLOGY_V5.md` | `i2b_prospective_topology.rs` | `e330ae2` / `loom-v0.3.2-ul-cm-i2b-d` | **FROZEN** | NO (Private) | Prospective V5 & SCC authority |
| **I2-P / I3 Cutover** | `USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md` | Contract C1/C2 | `ed36b97`, `0aa0e07`, `26ae53f` | **FROZEN** | NO | Atomic cutover specification |
| **I2-P-A Contract** | `USAGE_LINEARITY_CM_I2_P_A_C1.md` | Contract C1 | `82cc23e` | **FROZEN** | NO | Witness & candidate contract |
| **I2-P-A Initial** | `USAGE_LINEARITY_CM_I2_P_A_IMPLEMENTATION_REVIEW_INPUT.md` | `i2p_private_candidate.rs` | `0a7155f` (review: `4347891`) | **BLOCKED / REPAIR REQ** | NO | Rejected for freeze by R1 review |
| **I2-P-A-R1 Commits**| Commit log (`6acf65e`, `4fcd3e1`) | Candidate hardening & stack bounds | `4fcd3e1` (HEAD) | **PRIVATE IMPLEMENTATION** | NO | First two R1 source repairs |
| **I2-P-A-R1 Current**| `USAGE_LINEARITY_CM_I2_P_A_R1_IMPLEMENTATION_REVIEW_INPUT.md` | Uncommitted diff + `authority_observation.rs` | Working tree dirty | **UNDER REVIEW** | NO | Neutral observer, admission bounds |
| **I3-A .. I3-E** | `USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md` | None | None | **NOT AUTHORIZED** | NO | Atomic V5 EffectAudit migration |
| **UsageLinearity** | `USAGE_LINEARITY_AUDIT_CONTRACT.md` | None | None | **PLANNED** | NO | Downstream Wave 1 phase |

---

## 5. Review-History Compression

To understand how the compiler arrived at its current state without reading thousands of chat messages, review these compressed major inflection points:

```text
1. Checkpoint: EA-3B V2 / EA-4-C (Final EffectAudit Publication)
   Initial Problem: EffectAudit needed canonical SCC authority and final publication without leaking raw internal tables or opening optimizer backdoors.
   Important Correction: Created EffectAuditedCompilation sealing raw tables; added explicit compiler architecture compile-fail firewalls blocking old linker-to-LIR and raw optimizer entries; severed un-audited backend publication.
   Final Frozen Invariant: EffectAudit publishes sealed EffectAuditedCompilation over CallableTopology V4; pipeline stops at UsageLinearityAuditUnavailable.
   Why it Matters: Established the ironclad cutoff that prevents un-audited ASTs from reaching LIR or codegen.

2. Checkpoint: UL-CM-I2A (Source Identity Authority)
   Initial Problem: Callable materialization was using local AST node numbers and physical span paths as identity, which broke across passes and runs.
   Important Correction: Replaced local paths and spans with a validated target-independent source declaration coordinate system (SourceCompilationUnit, SourceDeclaration, BindingScope).
   Final Frozen Invariant: Source declarations have stable canonical byte encodings completely independent of physical file paths or AST allocations.
   Why it Matters: Underpins all prospective V5 identity domains.

3. Checkpoint: UL-CM-I2B-A through I2B-D (Prospective Topology V5 & SCCs)
   Initial Problem: Callable topology V4 lacked provenance-proven candidate origins, exact protocol meet semantics, and structured call-kind discrimination for dynamic call sites.
   Important Correction: Staged derivation into origin replay (I2B-A), subject requirements (I2B-B), candidate protocol meets (I2B-C), and prospective topology/SCC condensation (I2B-D). Frozen at tag loom-v0.3.2-ul-cm-i2b-d.
   Final Frozen Invariant: Detailed call relations, seven call kinds, and Tarjan SCC condensation are derived deterministically with strict resource meters.
   Why it Matters: Produced the prospective V5 topology required by UsageLinearity.

4. Checkpoint: UL-CM-I2-P / I3-CUTOVER Umbrella (C1 & C2)
   Initial Problem: Risk of an incomplete, multi-step migration from V4 to V5 breaking the compiler mid-flight, and conflating semantic source authority with operational graph authority.
   Important Correction: Enforced the two-witness architecture:
     (1) Exact Semantic Source Witness (binds the complete successful typed program, including usage and provenance);
     (2) Behavior Witness (binds only runtime call occurrences, relations, and SCC graph topology);
     Separated aggregate EffectAudit identity from local SCC operational identities; mandated atomic cutover (I3-E).
   Final Frozen Invariant: EffectAudit equations depend ONLY on the behavior witness; source-only changes preserve operational identities. Cutover must be atomic.
   Why it Matters: Prevents churn in EffectAudit operational caches when non-behavioral source metadata changes.

5. Checkpoint: UL-CM-I2-P-A Initial Review (Commit 0a7155f / Review 4347891)
   Initial Problem: Submitted I2-P-A implementation claimed strict resource bounding, but significant frozen predecessor work ran unmetered; readiness used post-hoc estimations; whole-table scans were present.
   Important Correction: Adversarial review REJECTED freeze. Mandated R1: neutral transaction-local observation for predecessor work, removal of whole-table scans, independent reconstruction encoders, and truthful failure stages.
   Final Frozen Invariant: Work must be bounded before execution; meters cannot estimate after the fact.
   Why it Matters: Direct cause of the active R1 review lane.
```

### Distinction Among Current Authority Layers
A replacement reviewer must strictly distinguish these six layers:
* **Exact Semantic Source Authority:** Complete validated typed program and predecessor lineage (`ExactCallableTopologyV5SourceWitness`).
* **Behavior-Only Topology Authority:** Pure runtime call graph, vertices, relations, and SCC condensation (`CallableBehaviorTopologyWitnessV5`). Excludes usage, origin, and capture details.
* **Validation Adjuncts:** Derived lookup indexes, readiness counters, and terminal V4 comparison reports. Inseparable validation material; fails closed if tampered; never enters semantic identity bytes.
* **EffectAudit Operational Authority:** Operational effect, failure, and resource summaries derived strictly from behavior-only topology.
* **UsageLinearity Authority:** Future consumer of exact source authority (linear/relevant usage obligations).
* **Physical / Backend Authority:** Layout, representation, ownership atoms, LIR, and machine code. Currently sealed and unreachable.

---

## 6. Audit of the Current Pipeline in Source

An independent inspection of the checked-out production source reveals the exact operational reality:

```rust
// In src/compiler/pipeline.rs:
CompilerPipeline::audit_effects(program)
  -> EffectAuditPipeline::run(program)
       -> EvidenceErasedMonoCatProgram::validate(program)
       -> crate::compiler::semantic_signature::derive(erased)
       -> CallableMaterialization::run(typed) // PUBLISHES V4!
       -> EffectAuditPreparationSession::begin(materialized, budgets)
       -> resolve_ea3d_outcome(outcome)
       -> resolve_ea3e(ea3d)
       -> EffectAuditFinalization::run(ea3e)
       -> Ok(EffectAuditedCompilation { audited })
```

### Production Source Realities
1. **CallableMaterialization Publishes V4:** In [src/compiler/callable_materialization.rs:L62](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization.rs#L62), the header is explicitly `b"LOOM\0CALLABLE_TOPOLOGY\0V4"`. In [src/compiler/mono_cat_phase.rs:L213](file:///c:/Users/gregg/Loom-release-repair/src/compiler/mono_cat_phase.rs#L213), `callable_topology()` returns this V4 topology.
2. **EffectAudit Consumes V4:** `EffectAuditPreparationSession::begin` consumes `CallableMaterializedMonoCatProgram` containing the V4 topology.
3. **UsageLinearity Cutoff is Absolute:** In [src/compiler/pipeline.rs:L733-739](file:///c:/Users/gregg/Loom-release-repair/src/compiler/pipeline.rs#L733-L739):
   ```rust
   pub fn lower_to_lir(&self, program: MonomorphizedMonoCatProgram) -> Result<LoweredCompilation, CompilerPipelineError> {
       let effect_audited = self.audit_effects(program)?;
       Err(CompilerPipelineError::UsageLinearityAuditUnavailable { effect_audited })
   }
   ```
4. **V5 Status:** `CallableTopology` V5 exists **exclusively as a private shadow module** (`src/compiler/callable_materialization/usage_linearity_handoff_v5/`). It has `#![allow(dead_code)]` and zero production callers.
5. **No Dual-Path or Fallback:** There are no feature flags, environment variables, or config toggles that allow a caller to select V5 in production.
6. **Backend Reachability:** Downstream components (`RepresentationClassifier`, `SSALowerer`, `OwnershipValidatedLirModule`, `legalize_storage`, `native_jit`) are reachable **only** via `#[cfg(test)] pub(crate) struct BackendRegressionPipeline` for regression tests.

---

## 7. Broader Compiler Roadmap & Wave Status

| Subsystem / Capability | Current Status in Repo | Implemented Authority | Next Planned Checkpoint | Wave / Deferred Status |
| :--- | :--- | :--- | :--- | :--- |
| **Parser / Binding / SurfaceGraph** | Implemented | Production | Maintenance | Wave 1 Baseline |
| **CatGraph / MonoCat Specialization** | Implemented | Production | Maintenance | Wave 1 Baseline |
| **Evidence Erasure / Semantic Typing**| Implemented | Production | Maintenance | Wave 1 (W1-SIG) |
| **CallableMaterialization** | Implemented (V4) | Production (V4) | Atomic Cutover to V5 (`I3-E`)| Wave 1 (W1-CM) |
| **CallableTopology V5 Candidate** | Under Review (R1) | Private Only | Review Verdict on R1 | Wave 1 (UL-CM-I2-P-A) |
| **EffectAudit (EA-1 .. EA-4)** | Implemented (V4-bound) | Production (V4-bound) | V5 Adapter (`I3-A`)| Wave 1 (W1-EA) |
| **UsageLinearityAudit** | Contract Frozen | Not Implemented | Implementation after I3 | Wave 1 (W1-UL) |
| **Target Signing** | Disconnected | Test / Regression | Wire to Audited Module | Wave 1 (W1-TGT) |
| **Certified Categorical Optimizer** | Disconnected | Test / Regression | Wire after Target Signing | Wave 1 (W1-OPT) |
| **Representation Classification** | Disconnected | Test / Regression | Wire after Optimizer | Wave 1 (W1-REP) |
| **Ownership Elaboration** | Disconnected | Test / Regression | Wire after Representation| Wave 1 (W1-OWN) |
| **SSA Lowering to LIR** | Disconnected | Test / Regression | Wire after Ownership | Wave 1 (W1-SSA) |
| **LIR Validation & Storage Legalizer**| Disconnected | Test / Regression | Wire after Lowering | Wave 1 (W1-VAL/LEG) |
| **Reference LIR Interpreter** | Implemented | Test / Oracle Only | Maintenance | Wave 0 / Wave 1 |
| **Native JIT Compiler** | Disconnected | Test / Regression | Wire after Legalization | Wave 1 (W1-JIT) |
| **Portable Native AOT** | Stubbed (`aot_backend.rs`)| Explicitly Unavailable | Historical Recovery | Wave 6 (Deferred) |
| **Rank-1 Generics & Vector Fold** | Partial / Historical | Pre-V0.3.2 Baseline | Public Profile Preview | Wave 2A |
| **Finite AVSs & Pattern Matching** | Partial / Historical | Pre-V0.3.2 Baseline | Public Profile Preview | Wave 2B |
| **Linear-Tail Recursive AVSs (`List`)**| Design / Sub-spec | None | Wave 3A Kickoff | Wave 3A |
| **Branching Recursive AVSs (Trees)** | Spec / Gated | None | Wave 3B Decision Gate | Wave 3B |
| **Global MasterGraph & Lean Import** | Standalone crate (MG1-4)| Separate Crate | Bridge Integration | Wave 4 |
| **Managed String & Exact Rational** | Disconnected / Stubs | None | Wave 5 Kickoff | Wave 5 |
| **Continued-Fraction Real** | Spec Only | None | Extended Numerics | Wave 7 (Deferred) |
| **MAE / SRE / LoomLab** | Excluded | None | Excluded from Compiler | Research Only |

---

## 8. Adversarial Review Protocol & Hazard Register

The reviewer must act as an independent, adversarial gatekeeper. Do not give the benefit of the doubt. Require proof in source and tests.

### Severity Classification Scheme
* **`[BLOCKER]`**: A violation of frozen invariants, unobserved authority leakage, unsound meter accounting, potential panic, incomplete call graph, memory unsafety, or unauthorized production exposure. Halts progress; requires repair.
* **`[IMPORTANT HARDENING]`**: Non-blocking architectural risk, missing negative test coverage, fragile error mapping, or subtle maintenance hazards that should be corrected before freeze.
* **`[TEST/VERIFY]`**: A request for concrete execution evidence, stack-safety verification, or focused crucible validation.
* **`[FUTURE/DEFERRED]`**: Valid technical observations that belong to downstream waves (e.g. UsageLinearity, I3, Representation) and must not block the current lane.
* **`[REJECTED/OVER-SPECIFIED REVIEW SUGGESTION]`**: A suggestion from a reviewer that exceeds frozen contracts, demands speculative redesign, or reopens settled architecture. Must be rejected.

### Mandatory Review Checklist Questions
1. **Production Reachability:** Is any new or modified type reachable from production entry points?
2. **Authority Ownership:** Which phase owns this authority? Does it recreate authority owned by an earlier phase?
3. **Semantic vs Physical:** Does this construct leak physical facts (offsets, pointers, sizes, registers) into semantic identities?
4. **Scope Control:** Is the reviewer or implementer accidentally redesigning beyond the frozen contract?
5. **Target Independence:** Is the construct strictly target-independent where required?
6. **Transaction Atomicity:** Is publication atomic, move-only, and failure-restoring?
7. **Canonical Identity Purity:** Is identity stable and canonical independently of allocation order, memory addresses, or arena indexes?
8. **Pre-Operation Work Bounding:** Does the resource meter charge for work *before* the work is executed, rather than measuring the result after the fact?

### Top 14 Recurring Review Hazards
1. **Silent Fallback:** Catching errors and silently falling back to V4 or default values.
2. **Post-BoundGraph Name Resolution:** Trying to resolve identifiers by string or path lookup after `BoundGraph`.
3. **Physical Facts Leaking Upstream:** Introducing target sizes or layout modes into callable topology or effect signatures.
4. **Arena/Local IDs in Stable Identities:** Encoding `DefId`, `MonoCatId`, or local indexes into canonical byte strings.
5. **Incomplete Call Graphs:** Omitting isolated functions or failing to distinguish parallel call occurrences.
6. **Unsound Optimizer Facts Leaking Backward:** Using e-graph equivalences to rewrite semantic signatures before audits.
7. **Unchecked Reachability Assumptions:** Assuming dead code cannot be triggered without a proven terminal.
8. **Raw Padding/ABI Leakage:** Exposing coproduct padding or inactive union fields to byte inspection.
9. **Infinite Recursive Summary Growth:** Failing to use guarded fixed-point bounds on recursive call summaries.
10. **Linearity Information Loss:** Collapsing duplicable and linear values into a shared representation.
11. **Confusing Missing Historical Code with Fictional Architecture:** Believing that because old code had a feature, it is authorized in the clean rebuild without a contract.
12. **Confusing Canonical Order with Semantic Precedence:** Treating alphabetical or topological sort order as evaluation precedence.
13. **Shared Constructor for Independent Validation:** Having independent reconstruction call the same high-level builder as the authoritative constructor.
14. **Post-Hoc Resource Accounting:** Measuring the size of the completed artifact instead of bounding operations before execution.

---

## 9. Exact Active Checkpoint (Git & Source Audit)

* **Repository Directory:** `C:\Users\gregg\Loom-release-repair`
* **Current Branch:** `codex/w1-cm-t-r2`
* **Tracking Remote:** `loom-private/codex/w1-cm-t-r2` (Local branch is ahead by 10 commits)
* **Committed HEAD Commit:** `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`
* **Committed HEAD Subject:** `Bound private candidate peak reservation and stack fixtures`
* **Last Pushed / Tagged Baseline:** `loom-v0.3.2-ul-cm-i2b-d` at `e330ae2e28f7c79ee0d11447f7eb4f3ebaae15a7`
* **Protected File Hash:** `src/lib.rs` SHA-256 = `AE719ADF3F05473EFF7D882D9AAC082C89E8ED2BF91AB3AFE94758E45DCA2802` (Verified unchanged).
* **Worktree Cleanliness:** **DIRTY**

### Porcelain Status (`git status --porcelain=v1`)
```text
 M docs/audits/USAGE_LINEARITY_CM_I2_P_A_IMPLEMENTATION_REVIEW_INPUT.md
 M src/compiler/callable_materialization/usage_linearity_handoff_v5.rs
 M src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_origin.rs
 M src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet.rs
 M src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs
 M src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i2p_private_candidate.rs
 M src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_subject_requirement.rs
 M src/pcg/source_identity.rs
?? docs/audits/USAGE_LINEARITY_CM_I2_P_A_R1_IMPLEMENTATION_REVIEW_INPUT.md
?? src/compiler/callable_materialization/usage_linearity_handoff_v5/authority_observation.rs
```

### Uncommitted Diff Statistics
```text
8 tracked files changed: 10,240 insertions(+), 1,923 deletions(-)
2 untracked files:
  docs/audits/USAGE_LINEARITY_CM_I2_P_A_R1_IMPLEMENTATION_REVIEW_INPUT.md (221 lines, 13,956 bytes)
  src/compiler/callable_materialization/usage_linearity_handoff_v5/authority_observation.rs (392 lines, 14,864 bytes)
```

---

## 10. Deep Summary of the CURRENT Issue (UL-CM-I2-P-A / R1)

### A. What I2-P-A Is For
`UL-CM-I2-P-A` constructs the **private production-shaped CallableTopology V5 candidate** that bridges frozen prospective topology (`I2B-D`) to future EffectAudit migration (`I3`). It establishes:
1. The **Exact Source Witness** (`ExactCallableTopologyV5SourceWitness`).
2. The **Behavior-Only Witness** (`CallableBehaviorTopologyWitnessV5`).
3. The **Source/Behavior Binding** joining the two without circular dependencies.
4. The **Validation Adjuncts** (derived indexes, readiness counters, reconstruction witnesses) and terminal V4 comparison.
5. The **Prepared Token & Move-Only Commit** (`PreparedPrivateCallableMaterializedV5CommitV1` -> `commit_private_candidate`).
6. Zero production exposure: production remains V4-bound.

### B. What Was Frozen Before R1
Under [USAGE_LINEARITY_CM_I2_P_A_C1.md](file:///c:/Users/gregg/Loom-release-repair/docs/audits/USAGE_LINEARITY_CM_I2_P_A_C1.md) (commit `82cc23e`), the following were frozen and must not be altered:
* The single-owner transaction partition;
* The exact vs behavior witness split;
* The six stable identity domains (`LOOM\0EXACT_CALLABLE_TOPOLOGY_V5_SOURCE_WITNESS\0V1`, etc.);
* The 16 resource limit categories and unchanged default ceilings;
* Terminal V4 correspondence behavior;
* Restoration of the exact unmutated source on any recoverable failure.

### C. Why R1 Instrumentation Was Authorized
The initial implementation (`0a7155f`) failed review because substantial frozen predecessor work (I1, I2A, I2B-A/B/C/D) ran before the I2-P-A resource meter was engaged. Subsequent readiness calculations used post-hoc estimations of retained records rather than operational charges. R1 was authorized strictly to add **neutral transaction-local observation** to frozen predecessor routines so operations could be charged *before* execution without altering frozen semantic outputs.

### D. What the Instrumentation Exception Permits
* **Neutral Event Vocabulary:** `RecordVisit`, `CanonicalByteRead`, `CanonicalByteWrite`, `Operation`, `Ordering`, `PathMember`, `RecordReservation`.
* **No Semantic State:** The observer owns only callbacks/counters; it owns no AST or semantic data.
* **Predecessor Invariance:** Frozen modules expose an observed entry point (`_observed`), but their ordinary entry points and frozen logic remain intact.
* **Failure Latch:** Observer failure translates strictly to `ResourceLimitExceeded` or `ResourceCounterOverflow`.
* **Predecessor Admission Reservation:** Conservative pre-construction bound (`I2PA_PREDECESSOR_ADMISSION_RESERVATION_LIMIT = 12_582_912`) bounding initial inputs, D-owned copies, and reconstruction authority.
* **Eleven-Boundary Peak Census:** The canonical `peak_live_authority_records` is the exact maximum of 11 actual logical-authority censuses, strictly separated from the admission reservation.

### E. Most Recent Source-Review Findings (Verification Against Current Code)
The current uncommitted code was independently audited against the defects raised by the previous reviewer:

1. **[FIXED] Separation of Conservative Admission Allowance from Canonical Peak:**
   * *Location:* [i2p_private_candidate.rs:L147-150](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i2p_private_candidate.rs#L147-L150), [L400-422](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i2p_private_candidate.rs#L400-L422), [L6647-6661](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i2p_private_candidate.rs#L6647-L6661).
   * *Status:* Fully resolved. `I2PA_PREDECESSOR_ADMISSION_RESERVATION_LIMIT` is checked via `authorize_peak_reservation`, while `counters.peak_live_authority_records` records the exact maximum of the eleven observed logical censuses. Crucible tests assert that the admission reservation is strictly larger than the peak census.
2. **[FIXED] Ready-Set Key Copies:**
   * *Location:* [i2b_prospective_topology.rs:L5770-5795](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs#L5770-L5795).
   * *Status:* Fully resolved. Key removal from `ready` now explicitly charges `authority_observer.clone_retained_canonical(key, key.len())?` and insertions charge `copy_source_canonical_bytes`.
3. **[FIXED IN B, BUT DEFECT IN D] Deep Stable-Identity / Profile Clones:**
   * *Location:* [i2b_subject_requirement.rs:L773-800](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_subject_requirement.rs#L773-L800).
   * *Status:* Resolved in `i2b_subject_requirement.rs` via `clone_source_canonical` and `parameter_profile_clone_bytes`.
   * *Residual Defect in D:* Still present in `i2b_prospective_topology.rs` (e.g. line [L4106](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs#L4106): `expected.parameter_profile.clone()`, line [L3233](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs#L3233): `relation.protocol_ref.clone()`).
4. **[BLOCKER - STILL PRESENT] Canonical Comparisons Occurring Outside Observation:**
   * *Location:* [i2b_prospective_topology.rs:L2769-2771](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs#L2769-L2771):
     ```rust
     if reference.local != local
         || reference.semantic.canonical_bytes() != semantic.canonical_bytes()
     {
         return Err(I2bDTopologyError::MissingDirectInterface);
     }
     ```
   * *Status:* Open defect. In `direct_protocol_ref_observed`, the canonical bytes of `reference.semantic` and `semantic` are compared using raw slice `!=` instead of `authority_observer.compare_bytes`.
5. **[BLOCKER - STILL PRESENT] Direct-Protocol Lookup Clones:**
   * *Location:* [i2b_prospective_topology.rs:L2774](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs#L2774):
     ```rust
     Ok(reference.clone())
     ```
   * *Status:* Open defect. Clones `TopologyBoundCallableProtocolRefV5` (containing owned canonical byte buffers for `declaration` and `semantic`) without observation. Furthermore, line [L2867](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs#L2867) executes `shadow.owners.get(&target)...clone()` unobserved.

### F. Current Measured Admission Boundaries
From the focused probe `i2pa_measure_full_transaction_admission_boundary` in [i2p_private_candidate.rs:L7072-7125](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i2p_private_candidate.rs#L7072-L7125):
* **Acyclic Direct Chain:**
  * Largest accepted size: **12 owners**.
  * Immediately larger rejection: **13 owners** failing at stage `SuccessfulSourceValidation` on `I2-P-A canonical output bytes` (limit: `134_217_728`).
* **One Cyclic SCC:**
  * Largest accepted size: **11 owners**.
  * Immediately larger rejection: **12 owners** failing at stage `SuccessfulSourceValidation` on `I2-P-A canonical output bytes` (limit: `134_217_728`).
* **Critical Context:** This complete-transaction measurement accounts for full source, requirements, witness allocation, and reconstruction under unchanged default limits. It must **not** be confused with the synthetic 16,384-vertex primitive SCC fixture, which exercises only graph algorithms without full transaction payloads.

---

## 11. Strict "Do Not Reopen / Do Not Authorize" Register

The new reviewer is legally bound to enforce these restrictions:

### Do NOT Reopen (Settled Predecessor Architecture)
1. **Frozen Semantics:** Do not reopen I1, I2A, I2B-A, I2B-B, I2B-C, or I2B-D algorithms, records, or error discriminants.
2. **Witness Architecture:** Do not merge or redefine the Exact Source Witness and the Behavior-Only Witness.
3. **Identity Separation:** Do not reopen the C2 split between aggregate EffectAudit identity and local SCC operational identities.
4. **Transaction Ownership:** Do not alter the single-owner partition where the construction session owns the source and returns it on failure.
5. **Commit Model:** Do not add fallible checks or allocations to `commit_private_candidate`.
6. **V4 Production Baseline:** Do not attempt to alter production V4 CallableMaterialization until `I3-E`.

### Do NOT Authorize (Premature Forward Progress)
1. **Production V5 Publication:** Do not authorize exposing V5 in `src/compiler/pipeline.rs` or removing `#![allow(dead_code)]`.
2. **I3 Cutover:** Do not authorize `I3-A`, `I3-B`, `I3-C`, `I3-D`, or `I3-E` until `I2-P-A-R1` is frozen cleanly.
3. **EffectAudit Predecessor Migration:** Do not modify `EffectAuditPreparationSession` to consume V5.
4. **UsageLinearity Implementation:** Do not implement or publish `UsageLinearityAudit`.
5. **Downstream Unsealing:** Do not authorize TargetSigning, Optimizer, Representation, Ownership, LIR, JIT, or AOT integration into production.

---

## 12. Subsystem Source & Authority Map

| Concern | Canonical Documentation | Primary Source File(s) | Key Functions / Types |
| :--- | :--- | :--- | :--- |
| **Compiler Pipeline Driver** | `docs/compiler/pipeline-typestate-v1.0.md` | `src/compiler/pipeline.rs` | `CompilerPipeline`, `EffectAuditPipeline`, `audit_effects`, `lower_to_lir` |
| **V4 Callable Materialization**| `docs/compiler/CALLABLE_MATERIALIZATION_CONTRACT.md` | `src/compiler/callable_materialization.rs` | `CallableMaterialization::run`, `build_topology`, `CALLABLE_TOPOLOGY_V4_HEADER` |
| **EffectAudit Pipeline** | `docs/compiler/EFFECT_AUDIT_CONTRACT.md` | `src/compiler/effect_preparation.rs`, `effect_resolution.rs` | `EffectAuditPreparationSession`, `EffectAuditFinalization`, `EffectAuditedCompilation` |
| **Neutral Authority Observer** | `docs/audits/USAGE_LINEARITY_CM_I2_P_A_R1_IMPLEMENTATION_REVIEW_INPUT.md` | `src/compiler/callable_materialization/usage_linearity_handoff_v5/authority_observation.rs` | `AuthorityObservationV1`, `AuthorityWorkV1`, `compare_bytes`, `clone_source_canonical` |
| **I2A Source Identity** | `docs/compiler/USAGE_LINEARITY_CM_I2A_SOURCE_DECLARATION_CONTRACT.md` | `src/pcg/source_identity.rs` | `SourceCompilationIdentityContextV1`, `validate_source_identity_readiness_observed` |
| **I2B-A Origin Replay** | `docs/compiler/USAGE_LINEARITY_CM_I2B_A_ORIGIN_REPLAY.md` | `.../usage_linearity_handoff_v5/i2b_candidate_origin.rs` | `replay_candidate_origins_observed`, `CandidateOriginReplayV1` |
| **I2B-B Subject Requirements**| `docs/compiler/USAGE_LINEARITY_CM_I2B_B_SUBJECT_REQUIREMENTS.md` | `.../usage_linearity_handoff_v5/i2b_subject_requirement.rs` | `derive_subject_requirements_observed`, `CandidateSubjectRequirementV1` |
| **I2B-C Candidate Meets** | `docs/compiler/USAGE_LINEARITY_CM_I2B_C_CANDIDATE_PROTOCOL_MEETS.md`| `.../usage_linearity_handoff_v5/i2b_candidate_protocol_meet.rs` | `meet_candidate_protocol_outcomes_observed`, `NoCommonProtocol` |
| **I2B-D Prospective Topology**| `docs/compiler/USAGE_LINEARITY_CM_I2B_D_PROSPECTIVE_TOPOLOGY_V5.md`| `.../i2b_prospective_topology.rs` | `derive_prospective_topology_observed`, `TarjanCondensation`, `DSemanticLookupIndexesV1` |
| **I2-P-A Private Candidate** | `docs/compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md`| `.../i2p_private_candidate.rs` | `PrivateI2paConstructionSessionV1`, `commit_private_candidate`, `I2paMeterV1` |
| **AOT Backend Stub** | `docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md` | `src/codegen/aot_backend.rs` | `AotBackend`, `AotBackendError::HistoricalRecoveryRequired` |
| **Native JIT Engine** | `docs/audits/canonical-native-compilation-p2b3b.md` | `src/codegen/native_jit/` | `native_jit::compile`, `JitArtifact` (test regression only) |

---

## 13. Validation Provenance & Verification Evidence

### Standard Toolchain Environment
All reported validations bind to:
```text
CARGO_TARGET_DIR = C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS = 2
toolchain        = stable-x86_64-pc-windows-msvc
rustc            = 1.96.1 (31fca3adb 2026-06-26)
cargo            = 1.96.1 (356927216 2026-06-26)
host             = x86_64-pc-windows-msvc
```

### Independently Verifiable State (Checked by Current Audit)
* `git status --porcelain=v1` confirmed dirty (8 modified, 2 untracked).
* Protected `src/lib.rs` SHA-256 confirmed unchanged: `AE719ADF3F05473EFF7D882D9AAC082C89E8ED2BF91AB3AFE94758E45DCA2802`.
* Unobserved byte comparison and cloning defects confirmed by direct inspection of `i2b_prospective_topology.rs` (lines 2769-2774, 2867).

### Reported Historical Evidence (from Audit Records — NOT Re-run in this Step)
From `docs/audits/USAGE_LINEARITY_CM_I2_P_A_R1_IMPLEMENTATION_REVIEW_INPUT.md`:
* `cargo check --tests -j 2`: PASS.
* `cargo test --lib authority_observation::tests -j 2`: PASS (neutral helper ordering, exact read/write categories).
* `cargo test --lib i2pa_ --quiet -j 2`: PASS (14 passed, 1 ignored; exact limits & 11-boundary peak crucibles pass).
* `cargo test --lib i2pa_measure_full_transaction_admission_boundary -j 2 -- --ignored`: PASS (reported acyclic 12/13 and cyclic 11/12 boundaries).
* `cargo test --all-targets -j 2`: PASS (library 1,322 passed, 1 ignored; binary 1; negative ABI 2).
* `cargo test --all-features -j 2`: PASS (library 1,720 passed, 2 ignored; binary 1; negative ABI 2; doctests 11 passed).
* `cargo fmt --all -- --check`: PASS.
* `cargo xtask spec-check manifest`: PASS.

*(Note: These execution results are reported from project records. The reviewer must independently re-run them when verifying patches).*

---

## 14. Unresolved-Risk Register

| Risk / Defect | Severity | Source Evidence | What Closes It | Scope |
| :--- | :--- | :--- | :--- | :--- |
| **Unobserved direct comparison in D** | `[BLOCKER]` | [i2b_prospective_topology.rs:L2769-2771](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs#L2769-L2771) | Route slice comparison through `authority_observer.compare_bytes` | `direct_protocol_ref_observed` |
| **Unobserved canonical clones in D** | `[BLOCKER]` | [i2b_prospective_topology.rs:L2774, L2867](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs#L2774) | Route clones through `clone_source_canonical` or `clone_retained_canonical` | D lookup references |
| **Uncommitted R1 patch state** | `[BLOCKER]` | Working tree dirty; 2 untracked files | Fix source defects, run verification suite, commit to branch | Active branch |
| **Residual unobserved profile clones in D** | `[IMPORTANT HARDENING]` | [i2b_prospective_topology.rs:L4106, L3233](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs#L4106) | Audit remaining `.clone()` calls in D for canonical buffers | Prospective topology D |
| **Admission boundary regression risk** | `[TEST/VERIFY]` | [i2p_private_candidate.rs:L7072](file:///c:/Users/gregg/Loom-release-repair/src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i2p_private_candidate.rs#L7072) | Re-run ignored admission probe after cloning fixes to verify boundaries remain 12/13 and 11/12 | I2-P-A test suite |

---

## 15. What the Old Reviewer Learned the Hard Way

The previous review cycles uncovered subtle, recurring failure modes that every replacement reviewer must understand:

1. **Formal Authority vs Actual Authority:** Never assume an abstraction is safe because its type signature looks clean. In `I2-P-A`, the session appeared properly encapsulated, but an audit revealed that thousands of predecessor records were constructed and cloned before the session's meter was even instantiated.
2. **Registry Absence Treated as a Fact Without a Census:** If an entity is absent from an index or registry, you cannot treat that absence as an established negative fact without proving that the entire input universe was completely enumerated and searched.
3. **V4 Ordering Leaking into V5:** When constructing V5 fixtures, developers frequently reuse V4 AST helpers that construct nodes in a specific sequence. If V5's canonical ordering depends on AST construction order rather than deterministic sorting of stable canonical bytes, the artifact will fail closed under differential testing.
4. **Construction and Independent Reconstruction Sharing an Encoder:** True independent validation requires a *distinct* encoding path. If the validator calls the same helper that built the authoritative payload, bugs in that helper will simply validate themselves.
5. **Post-Hoc Resource Accounting:** A resource counter that checks `bytes.len()` after allocating a 64 MB buffer does not prevent resource exhaustion. Meters must charge an upper bound *before* the allocation or traversal takes place.
6. **Derived/Aggregate Identities Becoming Accidental Local Seeds:** An operational component (such as an SCC equation) must derive its identity strictly from its local behavior slice. If it incorporates the aggregate behavior witness hash as a seed, a localized change in one SCC will needlessly invalidate the operational identity of every disconnected SCC in the program.
