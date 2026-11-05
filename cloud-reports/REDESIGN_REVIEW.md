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
