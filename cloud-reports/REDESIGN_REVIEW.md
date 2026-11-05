# Loom: a code-grounded redesign review

Cloud session 1, step 2 · 2026-11-05 · branch `cloud/redesign-review-1`, built on `mainline/w1-fnd` at
HEAD `ff1089143f3911c6c7572c4713630d53f6a5fee1` (the step-1 map is `cloud-reports/CODE_MAP.md`).

**How to read the labels.**
- **SOURCE** is a stated fact. It cites either a CONTEXT section, as "(CONTEXT 4)", or a repository file with its line numbers. A result
  measured in this session is marked "run here" and is indicative only: Linux, Rust 1.97.0 and a debug build, not the owner's Windows and
  GNU Rust 1.96.1 setup.
- **INFERENCE** is my reasoning.
- **PROPOSED** is my suggestion.
- "Outside" marks what I know about other systems. I did not check it in this session.

## 0. The answer

*(Written last; see the end of the file until this section is filled in.)*

## 1. The thesis, restated

**In my words.** Loom bets that a compiler decides better when it answers three questions separately and checks each answer:
- **What a value means:** its value space, a set of values with a meaning, and the laws that hold for the chosen operation, such as
  associativity.
- **What the program may do with it:** its effects, how it may fail, and whether a copy or a drop is allowed.
- **How the machine stores it:** bytes, tags, reference counts and calling conventions.

Explicit links bind the three answers. Each stage publishes only a fully checked result; this is a "sealed" phase. Laws then apply only
where meaning permits, and storage can change without changing meaning. The same graph records should let LoomLab and the SRE
learn, prove and install structural shortcuts for problems such as exact TSP, and import Lean's mathematics. Programs are graphs: a repeated
part exists once.

| Part | Carried by (CONTEXT 2) | Status |
|---|---|---|
| Meaning | CatGraph and MonoCat, semantic signatures; MasterGraph and Lean import in `tools/` | **Partly built.** In the compiler a law is a bare name (`src/compiler/evidence.rs:61-65`), and MasterGraph is never read. |
| Permissions | EffectAudit, UsageLinearityAudit | **Effects working; usage specified only** (`src/compiler/pipeline.rs:736-742`). |
| Representation | classifier, OwnershipElaborator, LIR checkers, JIT | **Working,** on test routes only. |
| Sealed phases | typestates (`src/compiler/mono_cat_phase.rs:68-208`) | **Working** up to EffectAudited. |
| Graph form | the phase arenas, RepresentationGraph, MasterGraph | **Specified only,** for programs. |

**Not yet carried** (INFERENCE):
1. **The graph form is a name.** No program node is shared (section 3.3).
2. **No shared identity binds the dimensions.**
3. **Meaning and machine scalars share one type table** (`src/structure_graph.rs:6-30`).
4. **Discovery reaches the compiler only through one hand-built receiver** (CONTEXT 4).

## 2. Where the repository corrects or extends CONTEXT

| CONTEXT says | The repository shows (SOURCE) | Why it matters |
|---|---|---|
| 787 files, 26.8 MB (2.6) | 801 files, 27.05 MB. `src/pcg` is exactly 354,160 bytes, as CONTEXT says. | minor drift |
| "A production 'validated program' token would be new authority" (4) | A sealed production type already exists: `OwnershipValidatedLirModule` holds the module and its ownership report (`src/lir/validated.rs:12-24`), and the native back end consumes it. Only the interpreter takes a raw module and validates it again (`src/lir/interpreter.rs:763-776`). | Production reuse means giving one more consumer an existing sealed type, not inventing new authority. It is still the owner's decision (section 3.6). |
| E1 used a validate-once "receipt" (11.1) | The token proves identity by memory address while the module is borrowed (`src/lir/interpreter/validate_once_for_test.rs:81`). It is in-process only, and nothing hashes the module. | A receipt that outlives one process needs content hashing (section 3.6). |
| The correspondence check runs twice (4) | It re-derives the LIR from the private source and compares the two (`src/compiler/private_p0_s1/executable_lir.rs:916-946`). | The replay recomputes a fixed function of unchanged inputs (section 3.6). |
| Pipeline: target signing, then checked optimization (2.3; spec TARGET-PIPE-010, `docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md:1549-1551`) | On the test route, the optimizer runs before signing (`pipeline.rs:756-763`). That route also skips EffectAudit (`pipeline.rs:744-779`). The optimizer entry is `#[cfg(test)]`, and it is feature-gated off by default (`src/compiler/categorical_egraph.rs:535-576`). | No checked law rewrite runs in any default build. |
| MasterGraph feeds the compiler (2.2, 2.5) | The compiler uses `master_graph_types` once, in a test SHA-256 helper (`src/compiler/private_p0_s1/tests/gq_vertical_slice_receiver/wire.rs:20`). | The meaning dimension is disconnected. |
| (not stated) | Usage today is a stand-in: a parameter is "Consumed" only if its type contains a closure (`src/compiler/semantic_signature.rs:3224-3233`). | The four-class lattice has no code (zero hits for `Duplicable` in `src/`). |
| (not stated) | 13 files each carry their own non-cryptographic FNV-style hash (for example `src/compiler/callable_materialization.rs:6416-6432`). One SHA-256 and a canonical writer exist in `tools/master_graph_types/src/canonical.rs` (`StableDigest`, line 12; `write_digest`, line 326; `sha256`, line 396). | That code is the ready base for one identity scheme. |
| "Transpiling any Lean ... not started" (2.5) | Narrow Lean-to-Loom slices M1 to M6 exist: 10,621 lines in `tools/lean_transpiler/src/m1.rs` to `m6.rs`. Test bridges run them in the LIR interpreter (`src/compiler/private_p0_s1/tests/lean_m*_bridge.rs`). | Bounded transpiling has begun. |
| RepresentationGraph is a pilot (2.4) | The whole `loomlab` module is feature-gated (`src/lib.rs:17-18`) and imports nothing from the compiler. It already has 1-tree-certified TSP edge elimination with a checker (`src/loomlab/tsp/certified_elimination.rs:1-6`: "no compiler or search-frontier consumer"). It has Held–Karp, an exact algorithm, up to 21 cities (`src/loomlab/tsp/exact.rs:44`). | It is the natural base for scaling discovery (section 3.4). |
| The byte caps are placeholders (11.2) | `src/` holds 99 `const MAX_*` limits, almost all powers of two (22 of them are 1,048,576). One struct's defaults were already raised 32× (`.../i2p_private_candidate.rs:304`, `pre_32x_for_test`). | Placeholder caps are a pattern, not an exception. |
| The code builds against draft.5 (2.2) | `docs/spec/README.md:7` calls v0.5.0-review.2 "the installed target specification". The spec's own header says "not adopted or implementation authority" (spec line 5). | The authority documents disagree. |
| ~15–25 reviewed commits a week (8) | 115 commits in the 8 days from 2026-10-28 to 2026-11-04. Of these, 31 subject lines name managed sums and 21 name Lean (`git log`). | Throughput is higher than CONTEXT assumes, and much of it is spent away from the thesis path (section 3.5). |
| Status doc for MasterGraph | `docs/compiler/mastergraph-schema-v1.md:11-14` still calls the crate a placeholder. The crate has 31,873 lines and 194 tests. | stale |

**What I ran** (SOURCE, run here):
- **The build.** `cargo fetch --locked`, then `cargo test --locked --lib --no-run`, built in 4 min 13 s with 68 warnings.
- **The test inventory.** The binary lists 4,650 tests, 37 of them ignored. This matches the HEAD commit message's "4,642 to 4,650".
- **The production stop.**
  `compiler::backend_regression::guarded_match_tests::guarded_match_textual_backend_controls_preserve_outcomes_and_production_stop` passed in
  1.9 s. Its output shows small Loom programs running natively through the test route (`native=Returned`, interpreter agrees,
  `production_authority=0`). The same programs, on the production route, end in `UsageLinearityAuditUnavailable` with `lir_published=0`.
- **Sharing in source programs.** My script parses `.loom` source text and counts repeated subterms; it lives outside the repository. On the
  LL-PDP-1 receiver (`tests/fixtures/loomlab/LL_PDP1_ATTRIBUTION_RECEIVER.loom`) it counts 5,149 tree nodes but only 362 distinct subterms, a
  14.2× repetition. `p0_field` alone occurs 1,963 times. Over the 84 fixture programs it parses, the counts are 30,974 nodes and 3,683
  distinct subterms. The five largest programs repeat 12–14×; the median program of 50 nodes or more repeats 2.3×. **Caveat:** this is
  surface text with names compared as text; the compiler's internal graphs were not measured.
- **Timing.** The E1 token-control test (two links and three validations of the receiver) appears in section 3.6.

## 3. Task 1: the redesign

### 3.1 Keep, change, drop

| Part | Verdict | Why |
|---|---|---|
| The three dimensions | **Keep the design; change the data** (R1, R5) | The separation is the thesis. In the data, meaning and machine scalars still share one enum (SOURCE: `src/structure_graph.rs:6-30`). |
| Sealed phases | **Keep; add receipts** (R2) | They work and cost little. Checking, not running, dominates the cost (SOURCE: CONTEXT 4, 11.1). |
| Program graphs | **Change:** share nodes at the point-free MonoCat level (R3) | The front end re-enters every occurrence on purpose (SOURCE: `src/pcg/phases/binding.rs:446-447`). The large programs repeat 12–14× (SOURCE, run here). |
| EffectAudit | **Keep** | It works and is the public route's last sealed stage. |
| The usage lattice | **Keep the four classes; change how it is built:** derived capabilities plus a usage summary per definition, on the approved A0 profile first (R4). **Defer** declared ceilings (ADR 006, still open). | No code exists. The stand-in is "contains a closure" (SOURCE: `src/compiler/semantic_signature.rs:3224-3233`). |
| The V5 handoff (160,876 lines) | **Keep P0's staged plan; freeze anything beyond it** | A quarter of `src/` already prepares an audit that does not exist (SOURCE: CODE_MAP.md). |
| Laws in the compiler | **Change:** a law becomes a reference to MasterGraph (R6) | `LawId` is a closed enum of 12 built-in laws (SOURCE: `src/egraph/typed_pilot.rs:259-272`). So no library or Lean law can authorize a rewrite, against CONTEXT 1's aim. |
| The e-graph optimizer | **Defer** | It is test-only and feature-gated (SOURCE: `src/compiler/categorical_egraph.rs:535-576`), and is on no path to January. |
| MasterGraph | **Keep** MG1–MG4 and the Bool AND/OR slice. **Defer** the unadopted MG/SSG/PSG draft and a Mathlib-scale import. | One working link to the compiler is worth more than breadth (INFERENCE). |
| RepresentationGraph | **Keep; change** it to the shared fingerprint (R1), and add relaxation edges that carry certificates (3.4) | Its relaxation edges are where discovery meets proof. |
| Lean import | **Keep** M1–M6 and the two-model slice. **Point** new work at the lemmas the discovery loop needs. **Defer** "any Lean". | |
| Managed sums, part 5 | **Pause,** unless A0's census shows the work on A0's path | 31 of the last 115 commits name it (SOURCE: `git log`). |
| Placeholder caps | **Change the rule:** a new cap carries its derivation or a measured headroom | 99 `const MAX_*` limits exist, and the three caps that refuse are placeholders (SOURCE: CONTEXT 11.2). |

### 3.2 The changes

**R1. One fingerprint scheme (content addressing).**
- **What it is.** A *fingerprint* is a 32-byte code computed from bytes by a cryptographic hash, SHA-256. Equal bytes give equal codes, and
  different bytes practically never share one. Each artifact is written in one fixed byte form (a *canonical encoding*) and then
  fingerprinted. A node's encoding includes its children's fingerprints, so one root fingerprint covers everything under it; this is a
  *Merkle tree*.
- **Builds on existing code.** It reuses `CanonicalWriter`, `StableDigest` and `sha256` from
  `tools/master_graph_types/src/canonical.rs:12, 246-342, 396`, which MasterGraph already uses.
- **Serves.** It makes "explicitly bound" concrete: a binding becomes a pair of fingerprints. It also serves the graph form, the receipts, and
  one identity shared by the compiler, MasterGraph and LoomLab.
- **Cost.** PROPOSED: 3–6 packets. The shared module is small, but LIR has no canonical encoder: `LirModule` has 21 fields
  (`src/lir/module.rs`), and the encoder must cover every field the checker reads. Retiring the 13 FNV-style hashes is optional and can be
  gradual.
- **Pays back.** It enables R2's stored receipts and R3's census within 3–4 weeks.
- **Signal.** Linking the receiver twice gives equal fingerprints; the E1 control already links twice
  (`src/compiler/private_p0_s1/ll_pdp1_attribution_diagnostic_tests/reuse_e1_tests.rs:783-785`). Hashing costs under 1% of one validation.

**R2. Receipts in production.**
- **What it is.** It comes in three steps:
  1. the interpreter accepts the existing sealed `OwnershipValidatedLirModule` instead of validating again, as the JIT already does;
  2. a stored receipt (3.6) lets a new process skip validation;
  3. a safety account retires the repeated correspondence check.
- **Serves.** It makes a seal reusable, and it is what makes the discovery loop affordable.
- **Cost.** Step 1 is PROPOSED at 1–2 packets plus an owner decision. Step 2 needs R1. Step 3 needs one review.
- **Pays back.** At once. E1 removed a 0.913 share of the time over 80 runs of one program (CONTEXT 11.1), and every LoomLab experiment runs
  one program on many inputs.
- **Signal.** E1's arms, rerun through the production path, give identical outputs and a share of at least 0.9.

**R3. Shared program nodes** (the design is in 3.3).
- **Cost.**
  - A read-only duplication census: 1–2 packets.
  - A shared-node index with one memoized checker: PROPOSED 3–5.
  - A compact record format: 10–18 cards (CONTEXT 11.2), and only if the census supports it.
- **Pays back.** Checks become proportional to distinct content, not to the number of copies. Within two weeks, the census tests the
  byte-cap hypothesis.

**R4. The usage lattice, derived and summarized.**
- **What it is.**
  - **Derived capabilities.** Compute Duplicable and Discardable for each value space from its parts: a pair is duplicable if both of its
    fields are; a closure takes its capabilities from its captures; a recursive type gets them from a fixed point. This replaces the
    "contains a closure" stand-in.
  - **Usage summaries.** Give each definition one summary, recording for each parameter whether it is consumed, borrowed, copied or dropped.
    Check each body once against its own summary, and each call against the callee's summary, found by fingerprint.
- **Serves.** It serves dimension 2, and the handoff to dimension 3: the summaries tell OwnershipElaborator where retains and releases go.
- **Cost.** It fits inside the approved P0 and A0 plan (34–44 construction subjects, CONTEXT 5). The change is one design rule for the A0
  audit's records: refer to a summary, never copy an identity. PROPOSED: 1–2 extra design packets.
- **Pays back.** Record size grows with the number of definitions, not the number of call paths. That targets the component and summary
  growth the models predict (CONTEXT 5). It does not target the preparation guard (CONTEXT 11.2).
- **Signal.** Across census widths 1 to 16, summary bytes per definition stay flat.

**R5. Meaning apart from machine scalars.**
- **What it is.** Two tables and a checked link:
  - semantic value spaces in one table: Bool, Unit, 64-bit integers with a stated overflow behaviour, products, sums and carriers;
  - machine scalars in a layout table: `I8` to `F64`, `Pointer` and `MachineI64`;
  - an explicit *realization* record that binds a value space to a layout, checked at target signing.
- **Serves.** TARGET-SEM-001, and "one value space, several representations" (CONTEXT 2.2), which the SRE needs to compare representations.
- **Cost.** SOURCE, run here: 112 non-test uses of `ScalarStructure::` in 30 files, and 283 of `ConcreteStructure::` in 35 files. PROPOSED:
  4–8 packets. First, a one-packet guard: a source-scan test like `mono_cat_phase.rs:315-335` that forbids new machine scalars in the
  semantic phases.
- **Pays back.** The guard pays back at once; the split, after A0 runs.
- **Signal.** The guard passes, and no semantic-phase file imports `ScalarStructure`.

**R6. Laws by reference.**
- **What it is.**
  - `LawId` becomes a MasterGraph law fingerprint, and the 12 built-in laws become MasterGraph entries.
  - The Bool AND/OR associativity from the Lean two-model slice (CONTEXT 2.5) then authorizes one Loom rewrite, through the reassociation
    evidence. Its fields already bind the law, the evidence, the operational behaviours and the target (`src/compiler/reassociation.rs:111-128`).
- **Serves.** Thesis point 2 (Lean into Loom), and CONTEXT 1's aim that library authors can add meanings without changing the compiler.
- **Cost.** PROPOSED: 3–5 packets, after R1.
- **Signal.** Changing the snapshot's law changes its fingerprint, and the rewrite is refused.

### 3.3 Programs as graphs: what it should mean

PROPOSED, except where marked:
1. **Nodes and occurrences.**
   - **Terms.** A *node* is content: an operation and its children. An *occurrence* is one use of a node, at one place, with its source
     position.
   - **Store each distinct node once.** Before creating a node, look up its fingerprint and reuse the node if one exists; this is
     *hash-consing*.
   - **Positions belong to occurrences.** Today each arena keeps one source position per node (SOURCE: `src/pcg/arena.rs:37`), which assumes
     one place per node.
2. **Share at CatGraph and MonoCat, not earlier.**
   - These graphs are point-free: they have no variables (SOURCE: `src/pcg/cat_node.rs:5-6`). So equal content means equal meaning, without
     the environment problem that rules out sharing at binding.
   - A Curry node keeps its captured binders, and those binders go into its key.
3. **Identity is the fingerprint.** It covers the operation, the children's fingerprints and the semantic signature. Arena numbers stay as
   local handles.
4. **Sharing structure is not sharing work.**
   - **One node, many evaluations.** A shared node is still evaluated at each of its occurrences.
   - **Evaluating once needs permission from dimension 2.** In the receiver, the 1,963 `p0_field` projections may be merged; `p0_take`
     consumes `f`, so its occurrences must stay separate.
   - **Three roles.** The graph gives the opportunity, the permissions give the right, and the representation decides whether to keep a
     pointer or recompute. This is the thesis at work on one decision.
5. **Checkers.**
   - **Content-only facts are computed once per node** and stored by fingerprint: well-formedness, semantic type, effect and failure summary,
     and usage summary.
   - **Position-dependent facts are computed per occurrence,** from the node summaries. "Is `f` still owned here?" is one.
   - **Each checker declares which kind each of its facts is.** The main soundness risk is a stored fact that silently depended on position.
     So a control re-derives a random sample in full.
6. **Records.**
   - **References.** A record names a node or definition by its 32-byte fingerprint.
   - **Today** (SOURCE): a definition's identity is its full canonical byte string (`CanonicalDefinitionIdentity(Box<[u8]>)`,
     `src/pcg/callable_topology.rs:221-225`), so every record that mentions a definition carries all of it. Separately, `CandidateFlowTree`
     turns each shared type into a fresh tree (`src/compiler/callable_materialization.rs:1667-1675`).
   - INFERENCE: these are the likely places where the repetition hypothesis bites.
7. **Test before building.**
   - **The census.** It reads the existing encoders' output on A0's shapes. For each record it reports the bytes as they are now, and the
     bytes if each repeated identity were a reference. Preparation and the component and summary records get separate accounts.
   - **The rule** (PROPOSED). A saving below 25% on the component and summary records drops the compact format; a saving above 2× commissions
     it.
   - **Preparation keeps its own route:** the census, then the 8 MiB account. It is only 3–9% over, and a compact format is not expected to
     fix it (CONTEXT 11.2).
   - **My source counts** (14.2× and 12–14×) only bound what sharing could find. They say nothing yet about record bytes.

### 3.4 The discovery loop

**Today** (SOURCE):
- G3 holds only at n = 5, and E2 needs a new Lean theorem for each larger size (CONTEXT 4).
- Checking takes 93% of the time; B1 removes 91.3% of it (CONTEXT 4, 11.1).

**What has to change** (PROPOSED):
1. **Take checking out of the loop** (R2, step 1). Without it, no search shorter than about a second can show: CONTEXT 4 and 11.1 put a
   4.4 ms search against 14.8 s of validation.
2. **Prove once for every size.**
   - **The lemma.** Replace a theorem for each n with one Lean lemma for all n: "if the cost so far plus a *lower bound* (a number no
     completion can beat) exceeds the best tour found, no completion is better".
   - **The bound is a parameter:** any procedure whose soundness is proved once.
   - **Per run,** the receiver computes the bound and checks the inequality. These are premise checks, as G3's already are.
3. **Learn the proposer, not the rule.**
   - **What the SRE learns:** which bound to use, the branching order, and *potentials*. Potentials are numbers added to each city's edges
     that tighten a *1-tree* bound; a 1-tree is a spanning tree plus two edges at one city, and every tour is one.
   - **Soundness never rests on what was learned,** because every pruning is checked.
   - **Exact solvers already work this way** (outside): Concorde's linear-programming bounds, and SAT solvers' learned clauses, checked
     through DRAT proof logs.
4. **Reuse LoomLab.** Its 1-tree certificates with an independent checker (`src/loomlab/tsp/certified_elimination.rs`), Held–Karp answers up
   to 21 cities (`exact.rs:44`) and RepresentationGraph's typed relaxation edges (CONTEXT 2.4) already form this design, in Rust. The new work
   is to move the checker into the Loom receiver and the lemma into Lean.
5. **Let the receiver grow.**
   - **Today** (SOURCE): the n = 5 receiver is generated text. Its state is a 13-field nested pair, read through chains of up to 13
     projections.
   - **The fix.** Shared nodes (R3) and an indexed state make its size track distinct content.
   - **The risk** (INFERENCE). Without them, E2 may hit the private route's caps, as A0 did.
6. **Bind the rule to the meaning,** which is an E2 prerequisite (CONTEXT 4). The admission record carries three fingerprints (R1): the Lean
   statement's, the value space of the cost table's (non-negative integers, as `certified_elimination.rs:3` requires) and the receiver's
   MonoCat graph's.

**Why larger n can pay** (INFERENCE; CONTEXT 4 says this is not established). A 1-tree bound costs about n² operations per check, while the
symmetric search grows as (n−1)!/2 tours. At n = 5 the whole space is 12 tours, so nothing measurable could be saved.

### 3.5 The order, and what to stop

| Weeks from 2026-11-05 | Steps | What they unblock |
|---|---|---|
| 1–2 | The owner's decision on R2 step 1; R1's link-twice determinism test; R3's duplication census; A0's small-program census (already running, CONTEXT 11.2); the lemma on paper; R5's guard | the go or no-go for each later step |
| 3–5 | R2 step 1 in production; R1's module and LIR encoder; E2 registered in the lemma-and-certificate form; the 8 MiB preparation account | E2; A0's preparation |
| 6–8 | E2 at n = 8, then 10–12, with receipts; A0's usage profile with summary records (R4); compact records, only if the census passed | the safe and balanced bets |
| 9–12 | the A0 native demonstration attempt; SRE-proposed potentials at n = 12–16; R6 for one law; R5's split, if capacity remains | the January package; the bold bet |

**Stop, to fund this** (PROPOSED):
1. managed-sum part-5 work not on A0's path;
2. Lean theorems for each problem size;
3. Lean speed probes beyond Direction 1's registered arms (CONTEXT 6.3);
4. new V5 handoff layers beyond P0's 17 stages.

### 3.6 Trusting earlier checks

**What a receipt must cover** (PROPOSED). A receipt says that this checker accepted this artifact, under these conditions, with these
outputs. It is void if any of the following changes:
1. **The program:** the fingerprint of the checked artifact. For LIR, that is the module plus the private source authority it is compared
   against.
2. **The compiler:** the fingerprint of the binary, or of the source tree, `Cargo.lock`, the toolchain and the enabled features. Features
   change the code; `Cargo.toml` defines 7.
3. **The libraries:** the runtime ABI and primitive-semantics identities, which the session already carries (`pipeline.rs:65-71`); the
   MasterGraph root (`tools/master_graph_types/src/snapshot.rs:97`); and the Lean source and `.olean` hashes wherever a proof is used. M5
   already binds those hashes.
4. **The settings:** the target, every limit, the floating-point and resource-failure policies, and the coverage profile with its version.
   The amendment requires the result to be qualified to "loom.native-profile.a0 version 1"
   (`docs/roadmaps/LOOM_DECISIONS_2026-11-03.md:67`).
5. **The outputs:** fingerprints of the ownership report and the cleanup map, so that a reuse returns exactly what a fresh check would.
6. **The receipt format's own version.**

Checks that depend on the input never go into a receipt: limits and fresh state stay per run (0.36 s in all, CONTEXT 4).

**Keying a receipt.** There are two ways (PROPOSED):
- **By inputs:** source, compiler and settings, the way Bazel and Nix key builds (outside).
  - It is cheap now: the E1 driver already pins the SHA-256 of the executable and of the input tables (`reuse_e1_tests.rs:413-423`).
  - It trusts the compiler to be deterministic, which R1's link-twice test checks.
- **By content:** the module's own fingerprint. This needs R1's encoder, and it is what partial re-checking needs.

Start with inputs, and move to content with R1.

**Re-check only what changed.** Yes, at the granularity the checks depend on:
- **Function-level receipts first.** The validator already works per function (`src/lir/validator.rs:1547-1562`), and so do the ownership
  reports (`interpreter.rs:794`). So an edit re-checks its own function plus the module-level cross-checks.
- **Node-level fingerprints come later.** Unison's hash-named definitions (outside) are the model. They pay off for the content-only facts of
  3.3, not for position-dependent ownership.

**The repeated correspondence check (B2).** It recomputes `derive(source)` and compares the result (`executable_lir.rs:933`).
- **The argument** (INFERENCE). The module cannot change while the token borrows it (`validate_once_for_test.rs:31-35`). If `derive` is also
  deterministic, which is testable, the replay must give the same answer. A sealed type that records the source fingerprint and the deriver's
  build therefore makes the replay redundant.
- **Its status.** This is the safety account the owner asked for (CONTEXT 4). It is an argument, not evidence, and it needs review.
- **Audit sampling.** Re-run the full check on a fixed sample, such as the first and last run of each experiment. That insures cheaply
  against a receipt bug.

**Stronger certificates.**
- **Digital signatures** prove who issued a receipt; signing and checking take microseconds (outside). Worth it only once receipts cross
  machines or go out with published LoomLab results. Not before January.
- **Proof-carrying code** ships a proof that a small checker verifies (outside: Necula and Lee, 1996–97). Adopt it now, for discovery: the
  bound certificates of 3.4 are exactly this.
- **Zero-knowledge proofs such as zk-SNARKs** let a verifier check a claim without seeing the data, or without re-running the work. Producing
  one costs orders of magnitude more than the computation it proves (outside). Loom needs neither property, so skip them for this horizon.

**Run here** (SOURCE): the ignored test `ll_pdp1_reuse_e1_token_controls` passed in 692 s. Its own note says it does two links and three
validations of the receiver in "about 2 minutes" on the owner's machine. The four cheap E1 tests passed in 0.64 s.
- **What this shows.** The token controls hold here too: a token refuses a different module, and arms B1 and B2 match arm A's errors,
  cleanups and outputs under two injected faults.
- **What it does not show.** The wall time reflects this machine, not the owner's numbers.
- **A question it raises** (INFERENCE). Checking a 3-function program for about 15 s (CONTEXT 11.1) means either that the LIR is much larger
  than its 5,149-node source, or that some checks grow faster than the program. The owner's attribution says the time goes to FunctionStructure
  and OwnershipReport (CONTEXT 4).
- **A cheap test** (PROPOSED). Count the receiver's LIR instructions, and time those two phases on receivers generated at n = 4, 5 and 6.

## 4. Task 2: the best bets

All odds below are my estimates (INFERENCE), not measurements.

### S1 (safe). Checked once, run many: E2 at n = 8 with production receipts

1. **What it is.** The interpreter accepts the sealed validated module (R2, step 1). E2 (CONTEXT 4) then runs with validation done once per
   program.
2. **What success shows.** A registered n = 8 run: modes 0 and 1 on frozen tables, every result identical, validation counted once, and the
   net time saved by pruning, with a bootstrap interval.
   - **It proves** that a Lean-proved pruning rule saves net time in Loom's checked interpreter, or honestly that it does not.
   - **It does not prove** native speed or discovery; G3 is a rediscovery.
3. **Cost.** R2 step 1 plus E2's prerequisites (CONTEXT 4): PROPOSED 8–12 packets.
4. **The first cheap test** (weeks 1–2). A counting model in LoomLab's Rust: no Loom, no timing, ground truth from Held–Karp. For n = 5 to 9,
   it counts the nodes the rule prunes against the premise checks it pays for.
   - **Continue** if pruned nodes per check rise towards 1 by n = 8.
   - **Drop G3 for 3.4's bound family** if they stay near n = 5's 276/3,696 = 0.075 (CONTEXT 4).
5. **How it most likely fails.** The checks grow as fast as the pruning; the model shows it in two weeks. The second risk is the receiver
   hitting a private-route cap, which would show in weeks 3–5.

### S2 (safe floor). A0 native through the public route, at the smallest width that passes

1. **What it is.** Track 1 (CONTEXT 5) under the approved profile, with R4's rule for the records. It aims at the widest A0 width that passes
   every gate, not at 16 inputs at any price.
2. **What success shows.** The public `compile_jit` produces native code for a named subset through every sealed stage, with outputs equal to
   the interpreter's.
   - **It proves** that the thesis pipeline runs end to end, on a subset.
   - **It does not prove** speed, generality or discovery.
3. **Cost.** The largest of the bets: 34–44 construction subjects (CONTEXT 5), together with the census and the 8 MiB account (CONTEXT 11.2).
4. **The first cheap test.** The running small-program census (CONTEXT 11.2).
   - **Continue** if widths 1 and 2 pass and bytes grow at most linearly with width.
   - **Narrow the demonstration** to the largest passing width if width 1 already fails.
5. **How it most likely fails.** A further placeholder cap appears at each new width, or the depth-77 stack check fails (CONTEXT 5). Each
   census step shows it.

### B1 (balanced). Programs as shared graphs, with compact records

1. **What it is.** R1 and R3: shared MonoCat nodes, content-only checks stored once per node, and records that refer by fingerprint.
2. **What success shows.** On A0's shapes and the LL-PDP-1 receiver:
   - bytes and checking time, before and after;
   - identical outputs, and identical refusals on the negative controls;
   - ideally, A0's 16-input shapes fitting their original caps.
   - **It proves** that graph form cuts the compiler's own costs on real programs.
   - **It does not prove** that the generated code is faster.
3. **Cost.** R1 plus R3. The compact format alone is 10–18 cards (CONTEXT 11.2).
4. **The first cheap test.** The duplication census, under 3.3's rule.
   - **Continue** above a 2× saving on the component and summary records.
   - **Drop** below 25%.
5. **How it most likely fails.** The repetition sits in position-dependent ownership data, which cannot be shared. Week 2 shows it.

### B2 (balanced). Certificate-carrying pruning at n = 12–16

1. **What it is.** The design in 3.4:
   - one Lean lemma for every n;
   - the Loom receiver checks 1-tree bound certificates;
   - potentials come first from the classical, unlearned method, subgradient optimization (outside: Held and Karp, 1970–71).
2. **What success shows.** A registered family at n = 12–16, with Held–Karp ground truth (`exact.rs:44`). Optimal costs are identical, every
   pruning has a checked certificate, Lean's kernel accepts the lemma, and net time is measured against an unpruned Loom search that also
   uses receipts.
   - **It proves** that a rule proved once gives a certified speed-up at sizes where search matters, inside Loom.
   - **It does not prove** that the bound is new: 1-tree bounds are 1970s mathematics. Nor does it prove competitiveness with Concorde.
3. **Cost.** PROPOSED 12–18 packets: the lemma, a receiver generator for larger n, and R2. K1 and K2 ran to 684 Lean lines (CONTEXT 6.4).
4. **The first cheap test.** In LoomLab's Rust, with the existing `certified_elimination` code, at n = 10–14: the work the bound saves against
   the work of computing it.
   - **Continue** if it saves at least twice its cost at n = 12.
5. **How it most likely fails.** Interpreted n²-per-node bound arithmetic in Loom costs more than the search it saves; the first Loom run
   shows it in weeks 6–8. A second risk is that the lemma needs a deeper formal treatment of the bound than planned, which would show in
   weeks 2–4.

### X1 (bold). The SRE learns certified guidance that beats the classical method

1. **What it is.**
   - **The goal.** The SRE (27,348 lines of `src/loomlab/sre_*` with 170 tests, SOURCE) learns potentials and branching orders from runs, so
     that a certified exact search on one instance family does less work than with subgradient potentials. Every pruning stays checked, so a
     bad proposal costs time and never correctness.
   - **The stretch.** Extract a general rule from what was learned and prove it in Lean: new mathematics in the owner's sense.
2. **What success shows.** On a registered family at n = 20–40, with frozen training and test splits and LoomLab's leakage rules (CONTEXT
   2.4): fewer certified nodes, or less time, than the classical baseline, with identical optimal tours and every certificate checked.
   - **It proves** that learned guidance helps a certified exact search on that family.
   - **It does not prove** a new theorem, unless the stretch lands, or a general TSP advance.
3. **Cost.** B2 first, then training and evaluation: PROPOSED 15–25 packets. It needs R1, R2 and, beyond 16 cities, R3.
4. **The first cheap test** (offline, in Rust). On Held–Karp-solved instances at n = 15–21: do potentials predicted from `sre_study`
   features close the bound gap faster on held-out instances than subgradient optimization started from zero?
   - **Continue** at 20% faster or better.
   - **Drop** if it is no better than a classical warm start.
5. **How it most likely fails.** The Held–Karp bound is already close to optimal, about 1% below on random Euclidean instances (outside:
   Johnson, McGeoch and Rothberg, 1996), which leaves little room. The offline test shows this in two weeks.
6. **Honest odds.** About 15% for a clear registered win on one family by January, and under 5% for the stretch.
