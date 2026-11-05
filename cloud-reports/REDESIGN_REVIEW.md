# Loom: a code-grounded redesign review

Cloud session 1, step 2 · 2026-11-05 · branch `cloud/redesign-review-1`, built from `mainline/w1-fnd` at HEAD
`ff1089143f3911c6c7572c4713630d53f6a5fee1`. Step 1's map is `cloud-reports/CODE_MAP.md`.

**Labels:** SOURCE cites a CONTEXT section, as "(CONTEXT 4)", or a repository path and lines; "run here" marks my own measurements,
indicative only (Linux, Rust 1.97.0, debug build; not the owner's Windows and GNU Rust 1.96.1). INFERENCE is my reasoning, PROPOSED my
suggestion, "outside" my unchecked knowledge of other systems.

## 0. The answer

1. **Make the thesis true in the code's data, not only in its documents.** Today the compiler shares no program node by content, nothing binds
   the three dimensions by a common identity, and the compiler's laws are a fixed list of 12 (sections 2 and 3.1).
2. **Six changes** (3.2): one SHA-256 fingerprint for each checked artifact and graph node (R1); production receipts, so a program is checked
   once and reused, which E1 showed pays (R2); shared nodes at the point-free MonoCat level, with a census first (R3); the usage lattice as
   derived capabilities plus a usage summary per definition, on the A0 profile (R4); meaning split from machine scalars (R5); laws held in
   MasterGraph, so a Lean-proved law can authorize a rewrite (R6).
3. **The discovery loop changes shape** (3.4): one Lean lemma for every size, plus a checked certificate for each pruning, reusing LoomLab's
   1-tree checker.
4. **Stop** (3.5): managed-sum part-5 work off A0's path, Lean theorems per problem size, extra Lean speed probes, and V5 layers beyond P0.
5. **Split** (5): safe 45% (A0 native at the widest width that passes, and E2 with receipts); balanced 35% (shared graphs, and certified
   pruning at n = 12–16); bold 20% (SRE-learned guidance at n = 20–40). Rebalance at weeks 2, 6 and 10.

## 1. The thesis, restated

**In my words.** Loom bets that a compiler decides better when it answers three questions separately, checking each:
- **What a value means:** its value space, a set of values with a meaning, and the laws that hold for the chosen operation, such as
  associativity.
- **What the program may do with it:** its effects, how it may fail, and whether a copy or a drop is allowed.
- **How the machine stores it:** bytes, tags, reference counts and calling conventions.

Explicit links bind the answers. Each stage publishes only a fully checked result; this is a "sealed" phase. Laws then apply only
where the meaning permits, and storage can change without changing the meaning. The same graph records should let LoomLab and the SRE learn,
prove and install structural shortcuts for problems such as exact TSP, and import Lean's mathematics. Programs are graphs: a repeated part
exists once.

| Part | Carried by (CONTEXT 2) | Status |
|---|---|---|
| Meaning | CatGraph and MonoCat, semantic signatures; MasterGraph and Lean import in `tools/` | **Partly built.** In the compiler, a law is a bare name (`src/compiler/evidence.rs:61-65`), and MasterGraph is never read. |
| Permissions | EffectAudit, UsageLinearityAudit | **Effects working; usage specified only** (`src/compiler/pipeline.rs:736-742`). |
| Representation | classifier, OwnershipElaborator, LIR checkers, JIT | **Working,** on test routes only. |
| Sealed phases | typestates, a distinct type per checked stage (`src/compiler/mono_cat_phase.rs:68-208`) | **Working** up to EffectAudited. |
| Graph form | phase arenas, RepresentationGraph, MasterGraph | **Specified only,** for programs. |

**Not yet carried** (INFERENCE):
1. **The graph form is a name.** No program node is shared by content (3.3).
2. **No shared identity binds the dimensions.**
3. **Meaning and machine scalars share one type table** (`src/structure_graph.rs:6-30`).
4. **Discovery reaches the compiler only through one hand-built receiver** (CONTEXT 4).

## 2. Where the repository corrects or extends CONTEXT

The middle column is SOURCE.

| CONTEXT says | The repository shows | So |
|---|---|---|
| 787 files, 26.8 MB (2.6) | 801 files, 27.05 MB | Minor drift. |
| A production "validated program" token would be new authority (4) | A sealed type exists: `OwnershipValidatedLirModule`, the module plus its ownership report (`src/lir/validated.rs:12-24`), which the native back end consumes. Only the interpreter re-validates a raw module (`src/lir/interpreter.rs:763-776`). | Reuse extends an existing seal to one more consumer; still the owner's decision (3.6). |
| E1 reused a "receipt" (11.1) | The token checks identity by memory address while borrowing the module (`src/lir/interpreter/validate_once_for_test.rs:81`): one process only, nothing hashed. | A lasting receipt needs hashing (3.6). |
| The correspondence check runs twice (4) | It re-derives the LIR from the private source and compares the two (`src/compiler/private_p0_s1/executable_lir.rs:916-946`). | The replay recomputes a function of unchanged inputs (3.6). |
| Signing, then checked optimization (2.3; spec `…v0.5.0-review.2.md:1549-1551`) | The test route optimizes before signing (`pipeline.rs:756-763`) and skips EffectAudit (`pipeline.rs:744-779`). The optimizer is test-only and feature-gated, built only when a flag is set (`src/compiler/categorical_egraph.rs:535-576`). | No checked law rewrite runs in a default build. |
| MasterGraph feeds the compiler (2.2, 2.5) | The compiler uses it once, in a test SHA-256 helper (`src/compiler/private_p0_s1/tests/gq_vertical_slice_receiver/wire.rs:20`). `docs/compiler/mastergraph-schema-v1.md:11-14` still calls the 31,873-line crate a placeholder. | The meaning dimension is disconnected. |
| (not stated) | A parameter counts as "Consumed" only if its type contains a closure (`src/compiler/semantic_signature.rs:3224-3233`). `Duplicable` appears nowhere in `src/`. | The usage lattice has no code. |
| (not stated) | 13 files contain their own FNV-style hashing, a simple non-cryptographic kind (e.g. `src/compiler/callable_materialization.rs:6416-6432`). SHA-256 and a canonical writer exist in `tools/master_graph_types/src/canonical.rs:12, 326, 396`. | A ready base for one identity scheme. |
| "Transpiling any Lean … not started" (2.5) | Lean-to-Loom slices M1–M6 exist: 10,621 lines in `tools/lean_transpiler/src/m1.rs` to `m6.rs`. Test bridges run them in the LIR interpreter (`src/compiler/private_p0_s1/tests/lean_m*_bridge.rs`). | Bounded transpiling has begun. |
| RepresentationGraph is a pilot (2.4) | All of `loomlab` is feature-gated (`src/lib.rs:17-18`) and imports nothing from the compiler. It has 1-tree-certified TSP edge elimination with a checker, but "no compiler or search-frontier consumer" (`src/loomlab/tsp/certified_elimination.rs:1-6`), and exact Held–Karp solving to 21 cities (`src/loomlab/tsp/exact.rs:44`). | The base for scaling discovery (3.4). |
| The byte caps are placeholders (11.2) | 99 `const MAX_*` limits, nearly all powers of two. One struct's limits were already raised 32× (`…/i2p_private_candidate.rs:304`). | Placeholders are the pattern, not the exception. |
| Code built against draft.5 (2.2) | `docs/spec/README.md:7` calls v0.5.0-review.2 "installed"; its header says "not adopted" (line 5). | The authority documents disagree. |
| 15–25 reviewed commits a week (8) | 115 commits in the 8 days to 2026-11-04; 31 subjects name managed sums, 21 Lean (`git log`). | Capacity exists, and much of it goes off the thesis path (3.5). |

**What I ran** (run here):
- **Build:** `cargo fetch --locked`, then `cargo test --locked --lib --no-run` (4 min 13 s, 68 warnings): 4,650 tests, 37 ignored, as the
  HEAD commit's message says.
- **Production stop:** `…guarded_match_textual_backend_controls_preserve_outcomes_and_production_stop` passed (1.9 s). Small programs ran
  natively on the test route (`native=Returned`, interpreter agrees, `production_authority=0`) and stopped at
  `UsageLinearityAuditUnavailable` (`lir_published=0`) on the production route.
- **Repetition in source:** a script outside the repository counted repeated subterms in `.loom` text. The LL-PDP-1 receiver
  (`tests/fixtures/loomlab/LL_PDP1_ATTRIBUTION_RECEIVER.loom`) has 5,149 tree nodes, 362 distinct (14.2×; `p0_field` 1,963 times). The 84
  parsed fixtures have 30,974 nodes, 3,683 distinct; the largest five repeat 12–14×, the median 2.3×. Caveat: surface text, names compared
  as text.
- **E1 timing:** 3.6.

## 3. Task 1: the redesign

### 3.1 Keep, change, drop

The "Why" column is SOURCE unless marked otherwise.

| Part | Verdict | Why |
|---|---|---|
| The three dimensions | **Keep; change the data** (R1, R5) | Meaning and machine scalars share one enum (`src/structure_graph.rs:6-30`). |
| Sealed phases | **Keep; add receipts** (R2) | They work, and checking dominates the cost (CONTEXT 4, 11.1). |
| Program graphs | **Change:** share nodes at MonoCat (R3) | Every occurrence is re-entered on purpose (`src/pcg/phases/binding.rs:446-447`). The large programs repeat 12–14× (run here). |
| The usage lattice | **Keep** the four classes; **build** them as derived capabilities and summaries, A0 first (R4); **defer** declared ceilings (ADR 006, open) | No code; the stand-in is "contains a closure" (`src/compiler/semantic_signature.rs:3224-3233`). |
| The V5 handoff (160,876 lines) | **Keep** P0's plan; **freeze** the rest | A quarter of `src/` prepares an audit not yet written (CODE_MAP.md). |
| Laws | **Change:** refer to them in MasterGraph (R6) | `LawId` is a closed enum of 12 laws (`src/egraph/typed_pilot.rs:259-272`): no library or Lean law can authorize a rewrite, against CONTEXT 1's aim. |
| E-graph optimizer (it stores many equivalent forms of a program) | **Defer** | Test-only, feature-gated (`src/compiler/categorical_egraph.rs:535-576`). |
| MasterGraph | **Keep** MG1–MG4 and the Bool AND/OR slice. **Defer** the MG/SSG/PSG draft and any Mathlib-scale import. | One working link beats breadth (INFERENCE). |
| RepresentationGraph | **Keep;** adopt R1's fingerprint; add certificate-carrying relaxation edges (3.4) | Where discovery meets proof. |
| Lean import | **Keep** M1–M6 and the two-model slice. **Aim** new work at the discovery lemma. **Defer** "any Lean". | Depth before breadth (INFERENCE). |
| Managed sums, part 5 | **Pause,** unless A0's census needs the work | Named in 31 of the last 115 commits (`git log`). |
| Placeholder caps | **New rule:** each new cap carries a derivation or a measured headroom | 99 `const MAX_*` limits (run here), and the three refusing caps are placeholders (CONTEXT 11.2). |

### 3.2 The changes

**R1. One fingerprint scheme (content addressing).**
- **What.**
  - A *fingerprint* is the 32-byte SHA-256 code of an artifact written in one fixed form (a *canonical encoding*): equal content, equal
    code; different content practically never collides.
  - Including children's fingerprints in a node's encoding makes one root cover everything below (a *Merkle tree*).
  - Reuse `CanonicalWriter`, `StableDigest` and `sha256` (`tools/master_graph_types/src/canonical.rs:12, 246-342, 396`).
- **Serves.** Binding (a pair of fingerprints), the graph form, receipts, and one identity across the compiler, MasterGraph and LoomLab.
- **Cost.** PROPOSED 3–6 packets: LIR has no canonical encoder, and `LirModule` has 21 fields (`src/lir/module.rs`). The FNV hashes can
  retire later.
- **Pays back.** R2's stored receipts and R3's census, within 3–4 weeks.
- **Signal.** Two links of the receiver (the E1 control links twice, `…/reuse_e1_tests.rs:783-785`) give equal fingerprints; hashing costs
  under 1% of a validation.

**R2. Receipts in production.**
- **What.** Three steps:
  1. The interpreter accepts the existing sealed `OwnershipValidatedLirModule`, as the JIT already does.
  2. A stored receipt (3.6) lets a new process skip validation.
  3. A safety account retires the repeated correspondence check.
- **Serves.** Reusable seals; an affordable discovery loop.
- **Cost.** Step 1: PROPOSED 1–2 packets plus the owner's decision. Step 2 needs R1. Step 3 needs one review.
- **Pays back.** At once: E1 removed 0.913 of 80 runs' time (CONTEXT 11.1), and LoomLab runs one program on many inputs.
- **Signal.** E1's arms, run through the production path, give identical outputs and a share of at least 0.9.

**R3. Shared program nodes** (see 3.3).
- **Cost.**
  - A census: 1–2 packets.
  - A shared-node index with one result-storing checker: PROPOSED 3–5 packets.
  - Compact records: 10–18 cards (CONTEXT 11.2), only if the census supports them.
- **Pays back.** Checks then scale with distinct content. The census settles the hypothesis within two weeks.

**R4. The usage lattice, derived and summarized.**
- **What.**
  - Duplicable and Discardable are derived for each value space from its parts: a pair is duplicable if both fields are, a closure from
    its captures, a recursive type by a fixed point.
  - Each definition gets one *usage summary*: for each parameter, whether it is consumed, borrowed, copied or dropped.
  - Each body is checked once against its own summary, and each call against the callee's summary, found by fingerprint.
- **Serves.** Dimension 2, and its handoff to dimension 3: the summaries tell OwnershipElaborator where retains and releases go.
- **Cost.** Inside the approved P0/A0 plan (34–44 subjects, CONTEXT 5), plus one record rule (refer to summaries, never copy identities):
  PROPOSED 1–2 design packets.
- **Pays back.** Records grow with definitions, not call paths: aimed at component and summary growth (CONTEXT 5), not preparation
  (CONTEXT 11.2).
- **Signal.** Summary bytes per definition stay flat across census widths 1 to 16.

**R5. Meaning apart from machine scalars.**
- **What.**
  - Value spaces in one table: Bool, Unit, 64-bit integers with a stated overflow behaviour, products, sums and carriers.
  - Machine scalars in a layout table: `I8`…`F64`, `Pointer` and `MachineI64`.
  - A *realization* record binds them, checked at target signing.
- **Serves.** TARGET-SEM-001, and several representations of one value space (CONTEXT 2.2), which the SRE needs.
- **Cost.**
  - 112 non-test uses of `ScalarStructure::` in 30 files, and 283 of `ConcreteStructure::` in 35 (run here).
  - PROPOSED 4–8 packets, after A0.
  - Now, one packet: a source-scanning test like `mono_cat_phase.rs:315-335` that blocks new machine scalars in semantic phases.
- **Signal.** The guard passes, and no semantic phase imports `ScalarStructure`.

**R6. Laws by reference.**
- **What.**
  - `LawId` becomes a MasterGraph law fingerprint, and the 12 built-in laws become MasterGraph entries.
  - The Bool AND/OR associativity from the Lean slice (CONTEXT 2.5) authorizes one rewrite, through the reassociation evidence. It already
    binds law, evidence, behaviours and target (`src/compiler/reassociation.rs:111-128`).
- **Serves.** Thesis point 2, and CONTEXT 1's aim that library authors can add meanings without changing the compiler.
- **Cost.** PROPOSED 3–5 packets, after R1.
- **Signal.** Change the snapshot's law, and the rewrite is refused.

### 3.3 Programs as graphs: what it should mean

PROPOSED, unless marked otherwise.
1. **Nodes and occurrences.**
   - A *node* is content: an operation and its children. An *occurrence* is one use of a node at one place.
   - Each distinct node is stored once and found by its fingerprint. This is *hash-consing*.
   - Source positions move to occurrences (today, one per node: SOURCE, `src/pcg/arena.rs:37`).
2. **Where to share: CatGraph and MonoCat.**
   - Both are point-free, with no variables (SOURCE: `src/pcg/cat_node.rs:5-6`, `src/pcg/mono_cat_node.rs:6`), so equal content means
     equal meaning, free of the variable-scope problem that rules out sharing at binding.
   - A Curry node (it builds a closure) adds its captured binders to its key.
3. **Identity.** A node's identity is the fingerprint of its operation, its children's fingerprints and its semantic signature. Arena numbers
   stay as local handles.
4. **Sharing structure is not sharing work.**
   - A shared node is still evaluated at each occurrence; evaluating it once needs dimension 2's permission.
   - In the receiver, the 1,963 `p0_field` projections may merge. `p0_take` consumes `f`, so it may not.
   - The graph offers, the permissions allow, the representation chooses pointer or recomputation: the thesis on one decision.
5. **Checkers.**
   - Content-only facts are computed once per node and stored by fingerprint: well-formedness, semantic type, and the effect, failure and
     usage summaries.
   - Facts that depend on position, such as "is `f` still owned here?", are composed per occurrence from those summaries.
   - Each checker declares each fact's kind. A stored fact that secretly depends on position is the main soundness risk, so a control
     re-derives a random sample in full.
6. **Records.**
   - Records name nodes and definitions by fingerprint.
   - Today (SOURCE), a definition's identity is its full canonical byte string (`CanonicalDefinitionIdentity(Box<[u8]>)`,
     `src/pcg/callable_topology.rs:221-225`), and it is copied into each record that mentions it. `CandidateFlowTree` also re-expands each
     shared type into a tree (`src/compiler/callable_materialization.rs:1667-1675`).
   - These are likely places for the repetition hypothesis to bite (INFERENCE).
7. **Test first.**
   - **The census** reads the current encoders' output on A0's shapes, changing nothing. Per record it reports the bytes now and with every
     repeated identity replaced by a reference, in separate accounts for preparation and for component and summary records.
   - **The rule.** If component and summary records shrink by less than 25%, drop the compact format. If they shrink by more than half,
     commission it. SEQ12 already attempts 1.7× its component cap, and its full demand is unobserved (CONTEXT 11.2), so a smaller saving
     cannot rescue it (INFERENCE).
   - **Preparation keeps its own route,** the census and then the 8 MiB account. It is only 3–9% over (CONTEXT 11.2).
   - **My source counts** bound what sharing could find. They say nothing about record bytes.

### 3.4 The discovery loop

**Today** (SOURCE): G3 holds only at n = 5, and E2 needs a new theorem for each size (CONTEXT 4). Checking takes 93% of the time; B1 removes
91.3% of it (CONTEXT 4, 11.1).

**What has to change** (PROPOSED):
1. **Take checking out of the loop** (R2, step 1). A 4.4 ms search is invisible beside 14.8 s of validation (CONTEXT 4, 11.1).
2. **Prove it once, for every size.**
   - **The lemma.** One Lean lemma covers all n: "if the cost so far plus a *lower bound* (a number no completion can beat) exceeds the best
     tour found, no completion is better".
   - The bound is a parameter (any procedure proved sound once); each run computes it and checks the inequality, as G3's premise checks do.
3. **Learn the proposer, not the rule.**
   - **The SRE learns** the bound, the branching order and the *potentials*: numbers added to each city's edges to tighten a *1-tree* bound
     (a spanning tree plus two edges at one city; every tour is one).
   - **Soundness never rests on the learning,** because every pruning is checked.
   - **Exact solvers work this way** (outside): Concorde, the leading exact TSP solver, uses linear-programming bounds; SAT solvers' learned
     clauses are checked through proof logs.
4. **Reuse LoomLab.** Its 1-tree certificates and checker (`src/loomlab/tsp/certified_elimination.rs`), Held–Karp answers to 21 cities
   (`exact.rs:44`) and RepresentationGraph's relaxation edges (CONTEXT 2.4) already form this design in Rust. What is new is the checker in
   Loom and the lemma in Lean.
5. **Let the receiver grow.** At n = 5 it is generated text whose 13-field nested-pair state is read through chains of up to 13
   projections. Shared nodes (R3) and an indexed state make its size follow distinct content; without them, E2 may hit the private route's
   caps as A0 did (INFERENCE).
6. **Bind the rule to meaning,** an E2 prerequisite (CONTEXT 4). The admission record carries fingerprints of the Lean statement, the cost
   table's value space (non-negative integers, `certified_elimination.rs:3`) and the receiver's MonoCat graph.

**Which change does what** (PROPOSED):
- **Cheaper:** R2, then R3 for the remaining checking cost.
- **More general:** the lemma-and-certificate form, bound to meaning by R1 and to MasterGraph laws by R6.
- **Larger than 5 points:** the lemma for all n, plus R3 and an indexed state.

**Why larger n can pay** (INFERENCE; not established, CONTEXT 4). A 1-tree check costs about n² operations, while the symmetric search grows
as (n−1)!/2 tours. At n = 5 there are only 12 tours, so nothing measurable could be saved.

### 3.5 The order, and what to stop

| Weeks from 2026-11-05 | Steps | Unblocks |
|---|---|---|
| 1–2 | the owner's decision on R2 step 1; R1's link-twice test; R3's census; A0's small-program census (already running, CONTEXT 11.2); the lemma on paper; R5's guard; section 4's two-week tests | the go or no-go for each later step |
| 3–5 | R2 step 1; R1's module and LIR encoder; E2 registered in the lemma-and-certificate form; the 8 MiB preparation account | E2; A0's preparation |
| 6–8 | E2 at n = 8, then 10–12, with receipts; A0's usage profile with summary records (R4); compact records, only if the census passed | the safe and balanced bets |
| 9–12 | the A0 native demonstration; SRE-proposed potentials at n = 12–16; R6 for one law; R5's split, if capacity allows | the January package; the bold bet |

**Capacity** (CONTEXT 8). Every packet above goes through the one writer and the one build slot. The two-week tests can likely run as
no-commit measurements on scratch copies, which the owner's exception of 2026-10-13 allows (`AGENTS.md:90`). If so, they spend measurer
time, not writer time (INFERENCE).

**Stop, to fund this** (PROPOSED):
1. managed-sum part-5 work that is not on A0's path;
2. Lean theorems for each problem size;
3. Lean speed probes beyond Direction 1's registered arms (CONTEXT 6.3);
4. V5 handoff layers beyond P0's 17 stages.

### 3.6 Trusting earlier checks

**What a receipt must cover** (PROPOSED). A receipt records that a checker accepted an artifact under stated conditions, with stated
outputs; it is void if any of these changes:
1. **The program:** the artifact's fingerprint. For LIR, that covers the module and the private source it is compared with.
2. **The compiler:** the binary's fingerprint, or the source tree's together with `Cargo.lock`, the toolchain and the enabled features
   (`Cargo.toml` defines 7).
3. **The libraries:** runtime-ABI and primitive-semantics identities (already in the session, `pipeline.rs:65-71`), the MasterGraph root
   (`tools/master_graph_types/src/snapshot.rs:97`), and Lean source and `.olean` hashes where a proof is used (M5 binds these already).
4. **The settings:** the target, every limit, the floating-point and resource-failure policies, and the coverage profile with its version,
   "loom.native-profile.a0 version 1" (`docs/roadmaps/LOOM_DECISIONS_2026-11-03.md:67`).
5. **The outputs:** fingerprints of the ownership report and the cleanup map, so that a reuse returns what a fresh check would.
6. **The receipt format's own version.**

Checks that depend on the input stay per run: limits and fresh state, 0.36 s in all (CONTEXT 4).

**Keying.**
- **By inputs** (source, compiler, settings, as Bazel and Nix key builds; outside). Cheap now, since the E1 driver already pins the
  executable's and tables' SHA-256 (`reuse_e1_tests.rs:413-423`); it trusts compilation to be deterministic, which R1's link-twice test checks.
- **By content** (the module's fingerprint). Needs R1's encoder, as partial re-checking does.
- **Start with inputs.**

**Re-check only what changed.**
- **Function-level receipts first:** the validator works per function (`src/lir/validator.rs:1547-1562`), as do ownership reports
  (`interpreter.rs:794`), so an edit re-checks its function plus module-level cross-checks.
- **Node-level fingerprints later** (outside: Unison names definitions by hash): they pay for 3.3's content-only facts, not for
  position-dependent ownership.

**The repeated correspondence check (B2).** It recomputes `derive(source)` and compares the result (`executable_lir.rs:933`).
- **The argument** (INFERENCE): the module cannot change while borrowed (`validate_once_for_test.rs:31-35`); if `derive` is deterministic
  (testable), the replay must agree, so a seal recording the source fingerprint and the deriving code's build makes it redundant.
- **Status:** the safety account CONTEXT 4 asks for; an argument for review, not evidence.
- **Insurance.** Re-run the full check on the first and last run of every experiment.

**Stronger certificates.**
- **Digital signatures** prove who issued a receipt, in microseconds (outside): worth it once receipts cross machines or accompany published
  LoomLab results, not before January.
- **Proof-carrying code** ships a proof that a small checker verifies (outside: Necula and Lee, 1996–97). Adopt it now, for discovery: the
  bound certificates of 3.4 are exactly this.
- **Zero-knowledge proofs** such as zk-SNARKs let a verifier check a result without seeing the data or re-running the work, but producing
  one costs orders of magnitude more than the computation (outside). Loom needs neither property: skip them.

**Run here** (SOURCE): `ll_pdp1_reuse_e1_token_controls`, skipped by default ("two links and three validations", "about 2 minutes" on the
owner's machine), passed here in 692 s, and the four cheap E1 tests in 0.64 s. A token refuses a different module, and arms B1 and B2 match
arm A's errors, cleanups and outputs under two injected faults. The time reflects this machine.
- **A question** (INFERENCE): about 15 s to check a three-function program (CONTEXT 11.1) means the LIR is much larger than its 5,149-node
  source, or FunctionStructure and OwnershipReport (CONTEXT 4) grow faster than the program.
- **The test** (PROPOSED): count the receiver's LIR instructions, and time those two phases at n = 4, 5 and 6.

## 4. Task 2: the best bets

All odds are my estimates (INFERENCE).

### S1 (safe). Checked once, run many: E2 at n = 8 with production receipts

1. **What.** R2 step 1, then E2 (CONTEXT 4), validating once per program.
2. **Success to show.** A registered n = 8 run: both modes on frozen tables, identical results, validation counted once, and the net time
   pruning saved, with a bootstrap interval (a confidence range from resampling).
   - **It shows** whether a Lean-proved pruning rule saves net time in Loom's checked interpreter. A null result is also an answer.
   - **It does not show** native speed or discovery: G3 is a rediscovery.
3. **Cost.** R2 step 1 plus E2's prerequisites: PROPOSED 8–12 packets.
4. **The two-week test.** A counting model in LoomLab's Rust (no Loom, no timing, Held–Karp ground truth) of nodes pruned against premise
   checks paid, for n = 5 to 9.
   - **Continue** if the nodes pruned per check rise towards 1 by n = 8.
   - **Switch to 3.4's bounds** if they stay near the n = 5 ratio of 276/3,696 = 0.075 (CONTEXT 4).
5. **Likely failure.** The checks grow as fast as the pruning, which shows in two weeks; or a private-route cap, which shows in weeks 3–5.

### S2 (safe floor). A0 native through the public route, at the widest width that passes

1. **What.** Track 1 (CONTEXT 5) under the approved profile, with R4's rule for records. It aims at the widest A0 width that passes every
   gate.
2. **Success to show.** The public `compile_jit` produces native code for a named subset, through every sealed stage, with outputs equal to
   the interpreter's.
   - **It shows** that the thesis pipeline runs end to end, on a subset.
   - **It does not show** speed, generality or discovery.
3. **Cost.** The largest bet: 34–44 subjects (CONTEXT 5), plus the census and the 8 MiB account (CONTEXT 11.2).
4. **The two-week test.** The small-program census that is already running (CONTEXT 11.2).
   - **Continue** if widths 1 and 2 pass and the bytes grow at most linearly with width.
   - **If width 1 fails,** hold and fix that gate first.
5. **Likely failure.** Another placeholder cap at each new width, or the depth-77 stack check (CONTEXT 5). Each census step shows it.

### B1 (balanced). Programs as shared graphs, with compact records

1. **What.** R1 and R3: shared MonoCat nodes, content-only checks stored once, and records that refer by fingerprint.
2. **Success to show.** On A0's shapes and the LL-PDP-1 receiver:
   - bytes and checking time, before and after;
   - identical outputs, and identical refusals on the negative controls;
   - ideally, the 16-input shapes fitting their original caps.
   - **It shows** that the graph form cuts the compiler's own costs on real programs.
   - **It does not show** faster generated code.
3. **Cost.** R1 plus R3. The compact format alone is 10–18 cards (CONTEXT 11.2).
4. **The two-week test.** The census, judged by 3.3's rule. Continue if component and summary records shrink by more than half; drop if
   they shrink by less than 25%.
5. **Likely failure.** The repetition sits in ownership data that depends on position, so it cannot be shared. Week 2 shows it.

### B2 (balanced). Certificate-carrying pruning at n = 12–16

1. **What.** The design of 3.4: one Lean lemma for all n, with 1-tree certificates checked by the Loom receiver. Potentials first come from
   the classical subgradient method, a standard tuning with no learning (outside: Held and Karp, 1970–71).
2. **Success to show.** A registered family at n = 12–16, with Held–Karp ground truth:
   - identical optimal costs;
   - a checked certificate for every pruning;
   - the lemma accepted by Lean's kernel;
   - the net time, against an unpruned Loom search that also uses receipts.
   - **It shows** that a rule proved once gives a certified speed-up inside Loom, at sizes where search matters.
   - **It does not show** a new bound (1-tree bounds date from the 1970s), or parity with Concorde.
3. **Cost.** PROPOSED 12–18 packets: the lemma, a receiver generator for larger n, and R2. For scale, K1 and K2 took 684 Lean lines
   (CONTEXT 6.4).
4. **The two-week test.** In LoomLab's Rust, with `certified_elimination`, at n = 10–14: the search work the bound saves, against the work it
   costs. Continue if it saves at least twice its cost at n = 12; otherwise drop the bet and move its share (section 5).
5. **Likely failure.** Interpreted bound arithmetic (about n² per node) costs more than it saves, seen in the first Loom run (weeks 6–8); or
   the lemma needs deeper formalization (weeks 2–4).

### X1 (bold). The SRE learns certified guidance that beats the classical method

1. **What.**
   - The SRE (27,348 lines in `src/loomlab/sre_*`, with 170 tests: SOURCE) learns potentials and branching orders from runs, so
     certified exact search on one instance family does less work than with subgradient potentials.
   - A bad proposal costs time, never correctness.
   - Stretch: extract a general rule and prove it in Lean, new mathematics in the owner's sense.
2. **Success to show.** A registered family at n = 20–40, with frozen training and test splits and LoomLab's leakage rules (CONTEXT 2.4).
   It needs fewer certified nodes or less time than the classical baseline, with identical optimal tours and every certificate checked.
   - **It shows** that learned guidance helps certified exact search on that family.
   - **It does not show** a general TSP advance, or a theorem unless the stretch lands.
3. **Cost.** B2 first, then training and evaluation: PROPOSED 15–25 packets. It needs R1 and R2, and R3 beyond 16 cities.
4. **The two-week test.** Offline, on Held–Karp-solved instances at n = 15–21: do potentials predicted from `sre_study`'s features close the
   bound gap faster on held-out instances than subgradient started from zero? Continue if they are at least 20% faster; drop if they are no
   better than a classical warm start.
5. **Likely failure.** The Held–Karp bound is already about 1% below optimal on random Euclidean instances (outside: Johnson, McGeoch and
   Rothberg, 1996), which leaves little room. The offline test shows it in two weeks.
6. **Odds.** About 15% for a clear, registered win on one family by January. Under 5% for the stretch.

## 5. The split

**Recommended** (PROPOSED), as shares of the team's capacity (the writer's commits plus the author, review and measurement lanes).
Infrastructure counts under the first bet needing it: R2 under S1, R1 under B1.

| Appetite | Share | Bets |
|---|---|---|
| Safe | **45%** | S2, A0 native: 35%. S1, E2 with receipts: 10%. |
| Balanced | **35%** | B2, certified pruning: 20%. B1, shared graphs: 15%. |
| Bold | **20%** | X1, SRE-learned guidance: offline at first, then in Loom once B2's test passes. |

**When to rebalance, and on what evidence:**
- **Week 2 (about 19 November): the five two-week tests.** A failed test frees its bet's share:
  - S1's goes to B2, which shares its receiver;
  - B1's goes to S2, whose cap accounts must then carry A0;
  - B2's goes to X1's offline work if X1 passed its test, and to S2 if not.
- **Week 6 (about 17 December):**
  - If A0 has not passed UsageAudited at width 1, move 10 points from bold to safe.
  - If E2 shows a net saving whose interval excludes zero, move 10 points from S1 to B2 and X1.
- **Week 10 (about 14 January): freeze.** Start nothing new; put what remains into the result closest to a checkable January
  demonstration.

**Unsettled.**
- CONTEXT 8's pace conflicts with the commit history (section 2), so these shares cannot yet be turned into packets per week.
- The owner's measurements, not mine, should make every continue-or-drop call.
