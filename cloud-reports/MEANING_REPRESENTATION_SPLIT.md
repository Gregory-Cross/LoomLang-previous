# Meaning apart from machine representation: an R5 prototype

Cloud session 7 · 2026-11-05 · branch `cloud/meaning-representation-split-1`, built from `mainline/w1-fnd` at
`ff1089143f3911c6c7572c4713630d53f6a5fee1`. It prototypes R5 of `cloud-reports/REDESIGN_REVIEW.md` (branch
`cloud/redesign-review-1`). This is a throwaway experiment: nothing here is merged.

**Labels.** SOURCE cites a repository path and lines. "Base" line numbers are at `ff10891`; "split" line numbers are on this branch.
"Run here" marks my own measurements: Linux, Rust 1.97.0, debug build, 4 cores. They are indicative only, not the owner's Windows and
GNU Rust 1.96.1 runs. INFERENCE is my reasoning; PROPOSED is my suggestion.

## 0. The result in plain words

1. **The split works in its smallest form.** The structure table that travels with every MonoCat program now holds only meaning:
   value spaces (unit, callable values, 64-bit integers, Booleans, carriers, products and sums). The machine scalars (`I8` … `F64`,
   `Pointer`, `MachineI64`) moved to a separate layout vocabulary, `MachineScalar`. A *realization* table binds a value-space node
   to the machine scalar that stores it. Target signing, an existing sealed phase boundary, checks that binding against the selected
   target. (SOURCE, split: `src/structure_graph.rs:1-290`, `src/compiler/representation_classifier.rs:419-428`)
2. **Meaning readers no longer see machine scalars.** These now read value spaces only:
   - semantic derivation's signature hints;
   - the P0 private semantic materializer;
   - the reassociation law's carrier check;
   - option fusion.

   Physical readers reach the machine scalar only through the binding:
   - the representation classifier;
   - the optimizer's planning cache and candidate fingerprint;
   - the collection-carrier registration.

   A source-scanning guard keeps the machine vocabulary out of twelve meaning-phase files. (SOURCE, split:
   `src/structure_graph.rs:373-410`)
3. **Tests: PAUSED, incomplete (see section 3).** The full runs were cut short. Where both runs got to (about 260 of 4,650 tests), the results match. The 35 targeted tests covering every changed or new test pass.
4. **What it makes possible.**
   - Laws can be checked, and rewrites justified, on meaning alone. The reassociation carrier check is target-free.
   - One value space can carry two explicit realizations, as the target specification requires
     (`docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md:253-257`): the 64-bit integers stored as a fixed `I64` or as
     the target's `MachineI64`.
   - The next step, a meaning-only rewrite phase that runs before any target is chosen, is now a local change to the optimizer's
     entry (section 4).
5. **What remains mixed** (section 5):
   - The optimizer still demands a target before it rewrites.
   - The candidate fingerprint is a planning identity that includes the realization.
   - Callable values, products and sums get their physical form from their node kind, not from a record.
   - Carrier meaning still sits in two side tables keyed by node.
   - The realization table rides inside the same `StructureGraph` through every semantic phase. A visibility rule and a guard test
     separate it from meaning, not the Rust type system.
   - The compiler still keeps two parallel meaning tables: `StructureGraph` and `CallableSignatureTable.objects`.

## 1. The mixing, mapped (base `ff10891`)

### 1.1 The mixed table

SOURCE (base):
- `src/structure_graph.rs:5-30` defines one node enum.
  - `ConcreteStructure` holds the value-space constructors `Unit`, `Product` and `Sum`, an erased callable node `Closure`, and
    `Scalar(ScalarStructure)`.
  - `ScalarStructure` lists `I8, I16, I32, I64, I128, F32, F64, Bool, Pointer` and `MachineI64`. `MachineI64` is commented "Used for
    tests and default mappings currently".
- The table travels with the program through every MonoCat typestate. `MonoCatArtifact` moves `(MonoCatModule, StructureGraph)`
  together (`src/compiler/mono_cat_phase.rs:4-13`) from `MonomorphizedMonoCatProgram` to `CallableMaterializedMonoCatProgram`
  (`:67-249`), and then into optimization and target signing.
- Three meanings lived on physical nodes and were recovered by side tables:
  - **Collection carriers** (`Vector<I64>`, `Vector<(I64, I64)>`) were `Scalar(Pointer)` nodes. A side table, `carrier_applications`,
    "prevents a parameterized carrier from being confused with another pointer-shaped value" (`src/structure_graph.rs:41-45`).
  - **The P0 private nominal sequence and task loan** were also `Scalar(Pointer)` nodes, marked in
    `p0_i64_sequence_materializations` (`:46-48, 79-108`). An unmarked `Pointer` "remains an unsupported physical scalar".
  - **Callable values** were one shared `Closure` node. Semantic derivation itself calls it "an erased physical carrier"
    (`src/compiler/semantic_signature.rs:2174-2177`) and reuses a single instance (`:3312-3321`).

### 1.2 Where meaning-level structures carry or depend on machine representation

| # | Place (base) | What happens | Kind |
|---|---|---|---|
| P1 | `src/compiler/semantic_signature.rs:3276-3325` (`materialize_structure`), called at `:1355-1365` | Semantic derivation writes the meaning `I64` as the machine scalar `Scalar(I64)`, `Bool` as `Scalar(Bool)`, and every callable as the one `Closure` node. | producer |
| P2 | `src/compiler/private_p0_s1/semantic.rs:1410-1442` | The P0 semantic materializer writes `P0I64Sequence` and `P0I64TaskLoan` as `Scalar(Pointer)` and marks them nominal. | producer |
| P3 | `src/compiler/vector_i64.rs:916-953`, `src/compiler/vector_pair_i64.rs:712-752` | Collection registration pushes the element as `Scalar(I64)` and the application as `Scalar(Pointer)` plus a side-table entry. | producer |
| P4 | `src/compiler/semantic_signature.rs:2201-2273` (`constrain_from_structure`) | Derivation hints read `Scalar(I64 \| MachineI64)` as the meaning `I64`. Any other machine scalar is refused as "unsupported scalar signature hint". | meaning reader of machine kinds |
| P5 | `src/compiler/semantic_signature.rs:1809-1853` (test-only `structure_matches_semantic_object`) | Same equivalence, `I64` or `MachineI64` to the semantic object `I64`. | meaning reader (test path) |
| P6 | `src/compiler/private_p0_s1/semantic.rs:1344-1399` (`validate_type`) | The P0 private check accepts `I64` only as `Scalar(I64)` and a sequence only as a marked `Scalar(Pointer)`. | meaning reader of machine kinds |
| P7 | `src/compiler/evidence.rs:104-113` (`AlgebraicModel.sort_mapping: Box<[StructureId]>`), `:55-58`, `:76-90` | A model's sorts and its operations' signatures point into the mixed table. A theory's sort is interpreted as a node that may be a machine scalar. | meaning stored as mixed nodes |
| P8 | `src/compiler/reassociation.rs:352-378, 465-479` | The law-authorization check ("the semantic carrier really is the fixed-width scalar") accepts `Scalar(I64 \| MachineI64)` and compares scalar *kinds* across a signature, so mixing `I64` and `MachineI64` was refused. | meaning check decided by representation |
| P9 | `src/compiler/option_fusion.rs:184-198` | "Trivial i64 structure" accepts `Scalar(I64 \| MachineI64)`. | meaning reader of machine kinds |
| P10 | `src/compiler/categorical_egraph.rs:557-560, 582-587, 614-618` | The optimizer refuses to rewrite without a `PhysicalPlanningContext` of structures and target: "target-bound optimization requires an exact physical planning context". | rewriting bound to target |
| P11 | `src/compiler/planning_cache.rs:452-536, 561-575` | Physical planning sizes each scalar by its node kind: `I8` (1,1) … `I128` (16,16); `I64` (8,8); `MachineI64` and `Pointer` from the target. | physical reader |
| P12 | `src/compiler/optimizer_fingerprint.rs:381-439` | The candidate fingerprint writes each node's scalar kind as a tag 0-9. | identity reader |
| P13 | `src/compiler/representation_classifier.rs:1592-1639` | The classifier maps `I64 \| MachineI64` to `LirType::I64`, `Bool` to `LirType::Bool`, and a marked `Pointer` to the P0 sequence; every other scalar fails as `UnsupportedScalar`. | physical reader |
| P14 | `src/compiler/representation_classifier.rs:418-435` | Target signing checked only that each definition's signature structures exist; it bound nothing. | sealed boundary, unused for binding |
| P15 | `src/compiler/vector_i64.rs:992-1010` | The supported application requires an element node of kind `Scalar(I64)`. | meaning reader of machine kinds |

Readers that only pass the table through, or read only `Product` and `Sum` (meaning), are below. (SOURCE, base; the second line
lists function signatures only.)
- `src/compiler/closure_plan.rs:544-560`; `src/compiler/vector_element_layout.rs:455-470, 516, 558, 670`;
  `src/compiler/associative_scheduling.rs:118-643`; `src/compiler/traversal_fusion.rs:214`; `src/compiler/vector_fusion.rs:179`;
  `src/compiler/monomorphization.rs:36`; `src/compiler/layout_translator.rs:9`.
- `src/egraph/typed_pilot.rs:24-25` (`PilotSignature.domain/codomain: StructureId`), `src/pcg/types.rs:208-209`
  (`TypeId::Concrete(StructureId)`), `src/pcg/dictionary.rs:17, 23` and `src/lir/types.rs:839-843` (`ConcreteMorphismSignature`) hold
  `StructureId`s without reading node kinds.

**Census** (run here, by a script outside the repository):
- **Method.** The script lists lines naming `ScalarStructure`, `ConcreteStructure` or `StructureGraph`. It separates test from
  non-test code by brace-matching `#[cfg(test)]` items and walking `mod` declarations.
- **Counts.** Base has 268 non-test lines in 24 files and 499 test lines.
- **Gaps.** The script does not recognize `cfg(all(test, …))` or `#[path]` modules, so a few test lines count as non-test (for
  example `src/compiler/categorical_egraph.rs:2797-2950`). The counts identify candidates; the table above was checked by hand.
- **Feature gates.** Many readers are behind pilot features: `categorical-egraph-pilot` for the planning cache, fingerprint,
  reassociation and associative scheduling, `traversal-fusion-pilot` for option fusion, and `heap-vector-pilot` for the vector
  modules (`src/compiler/mod.rs:17-91`). The default `cargo test --lib` never compiles them; section 3 checks them with all features.

## 2. The split (this branch)

### 2.1 Design

PROPOSED by R5, built here (SOURCE, split `src/structure_graph.rs`):
- **Meaning, one table.** `StructureGraph.nodes: PrimaryMap<StructureId, ConcreteStructure>` (`:143-147`) now holds value spaces
  only:
  - `Unit`;
  - `Closure`, any callable value, whose protocol identity stays in the callable signature table;
  - `Scalar(ScalarStructure)`, where `ScalarStructure` is now `{ I64, Bool }` (`:24-32`). `I64` means the integers −2^63 … 2^63−1.
    Overflow behaviour is stated per primitive (`I64AddWrapping`, `I64AddChecked`, …), not by the value space.
  - `Carrier`, a value space given by a constructor (`:36-55`);
  - `Product`, `Sum`.
- **Representation, a layout table.** `MachineScalar { I8, I16, I32, I64, I128, F32, F64, Bool, Pointer, MachineI64 }` with
  `layout(target) -> (size, alignment)` (`:56-89`). The planning cache's old size table moved here unchanged.
- **The binding.** `realizations: SecondaryMap<StructureId, Option<MachineScalar>>` (`:148-149`) holds explicit records.
  - A node without a record uses its value space's canonical realization (`canonical_realization`, `:90-102`): I64 to fixed
    `I64`, Bool to `Bool`, Carrier to `Pointer`, none for structural nodes.
  - `realizes` (`:103-117`) states which machine scalars can store which value space. `I64` admits `I64` and `MachineI64`, `Bool`
    admits `Bool`, `Carrier` admits `Pointer`.
  - Physical readers use `realization(id)` (`:206-214`).
- **The check at a sealed boundary.** `validate_realizations(target)` (`:216-245`) refuses three things:
  - a record naming a missing node;
  - a record whose machine scalar cannot store the node's value space;
  - a target layout with zero size or a non-power-of-two alignment.

  It runs in `validate_signing_artifact` (`src/compiler/representation_classifier.rs:419-428`). That is the body of
  `TargetSignedMonoCatProgram::validate` and of optimizer-candidate signing. It also runs on entry to `classify_vector_element`
  (`:636`), the element classifier that collection registration calls without a signed program. The refusal surfaces as
  `ClassificationError::Realization` (`src/compiler/errors.rs:172-173`).
- **Who writes records.** The semantic producers (derivation, P0) write meaning only, never a record: the canonical rule binds
  their nodes at signing. Physical producers record explicitly: collection registration records `Pointer` for its carrier
  (`src/compiler/vector_i64.rs:949-953`, `src/compiler/vector_pair_i64.rs:748-752`), and fixtures record `MachineI64` where they
  meant the machine integer.

Why canonical defaults rather than mandatory records (INFERENCE): mandatory records would make semantic derivation write
machine scalars, which is exactly the mixing to remove. The rule is a fixed, documented function, applied identically by signing and
by every physical reader.

### 2.2 What moved

SOURCE (split; `git diff ff10891..cloud/meaning-representation-split-1 --stat` for the full list):

| File | Change |
|---|---|
| `src/structure_graph.rs` (109 → ~440 lines) | Meaning-only `ScalarStructure` and `ConcreteStructure::Carrier`; `MachineScalar` with its layout table; `canonical_realization`, `realizes`, `RealizationError`; the `realizations` table with `push_realized`, `realize`, `recorded_realization`, `realization_records`, `realization`, `validate_realizations`; carrier registration takes a realization; P0 nominal markers sit on `Carrier`. Five new tests (`:290-440`), including the guard. |
| `src/compiler/representation_classifier.rs` | Binding checked at signing (`:419-428`) and element classification (`:636`); scalars and carriers classified by (value space, realization) (`:1611-1650`); one end-to-end signing test (`target_signing_checks_the_meaning_representation_binding`). |
| `src/compiler/errors.rs:172-173` | `ClassificationError::Realization`. |
| `src/compiler/planning_cache.rs:483-491` | Layout from `realization(…).layout(target)`; `scalar_layout` removed (moved to `MachineScalar::layout`). |
| `src/compiler/optimizer_fingerprint.rs:404-446` | The machine tag comes from the realization (`machine_tag`), so the bytes match the base encoding. |
| `src/compiler/semantic_signature.rs:1832-1835, 2216, 2266-2268` | Hints read meaning only; an unmarked `Carrier` hint is refused as "unsupported carrier signature hint". |
| `src/compiler/private_p0_s1/semantic.rs:1311-1318, 1384, 1427` | P0 sequences and loans become `Carrier`; the private route refuses any realization record, keeping its earlier strictness. |
| `src/compiler/reassociation.rs:358-379, 465-477` | The law carrier must be the I64 value space, however realized. |
| `src/compiler/option_fusion.rs:190` | `Unit \| Scalar(I64)`. |
| `src/compiler/vector_i64.rs:949-953`, `src/compiler/vector_pair_i64.rs:748-752` | Carrier registration records `MachineScalar::Pointer`. |

### 2.3 Tests changed

Mechanical changes keep each test's meaning exactly (SOURCE, split):
- 39 fixture sites that pushed `Scalar(MachineI64)` now push `Scalar(I64)` with a `MachineI64` realization record. That is 37 in
  `src/`, plus `tests/negative_abi.rs:20` and `examples/unique_heap_traversal_benchmark.rs:49`.
- Three fixtures in meaning-phase files use the test-only `push_i64_realized_as_machine_integer_for_test()`, so those files never
  name `MachineScalar`: `src/compiler/evidence.rs`, `reassociation.rs` and `semantic_signature.rs`.
- The handoff preservation check destructures every `StructureGraph` field. It now also names and compares `realizations`
  (`…/i2p_private_candidate.rs:7678-7724`).

**Tests that encoded the mixing itself** (each says what it now asserts):

| Test | Before | After |
|---|---|---|
| `reassociation::tests::malformed_wrapping_i64_signatures_are_rejected` | The row `(fields MachineI64, I64)` was refused: two realizations of one value space counted as two meanings. | Row removed. Under the split it is the same value space, so it moved to `equivalent_distinct_i64_signature_nodes_are_accepted` as an **accepted** row. Every meaning-level malformation (Bool fields, wrong arity, non-product) is still refused. |
| `reassociation::tests::equivalent_distinct_i64_signature_nodes_are_accepted` | `I64` and `MachineI64` carriers accepted. | The same two carriers, plus the mixed row above, accepted. |
| `semantic_signature::cp008_c469_equivalence_tests` (named case and random graphs) | "an unsupported scalar is refused" used an `I32` node; random draws produced `MachineI64` and `I32` nodes. | The named case uses an unmarked `Carrier` ("unsupported carrier signature hint"). Random draw 2 is I64 with a `MachineI64` record; draw 4 is `Carrier`. The RNG sequence is unchanged, and the frozen reference walk was updated in step with production. |
| `representation_classifier::cp008_stage8a_tests` (random graphs, reference classifier) | Random scalars `I64, MachineI64, Bool, Pointer, I8`. | Same draws as I64; I64 with a `MachineI64` record; Bool; unmarked `Carrier`; and I64 with an incompatible `I8` record, which the classifier still refuses as `UnsupportedScalar`. The frozen reference classifier was updated in step. |
| `vector_i64::tests::unsupported_element_application_is_rejected` | Element swapped for an `F64` node. | Swapped for a `Bool` value space (F64 is no longer a value space). |
| `backend_regression::native_jit::p0_s1_r5_raw_pointer_has_no_nominal_authority`, `private_p0_s1::p0_nominal_materialization_tests::*`, `private_p0_s1::tests` (two sites) | "Raw pointer" was a `Scalar(Pointer)` node. | It is an unmarked `Carrier`, still `UnsupportedScalar`. The nominal node is asserted to be `Carrier` realized as `Pointer`. |
| `ssa_lowerer::codex_h_s0001_f01` fixture walks; `representation_classifier::managed_sum_p1_capture_tests::shape` | Matched or pushed `Scalar(MachineI64)`. | Match or push `Scalar(I64)` with a `MachineI64` record. |

**New tests** (split):
- `src/structure_graph.rs:296-440`:
  - `canonical_realizations_bind_and_validate`;
  - `one_value_space_admits_two_recorded_realizations`;
  - `incompatible_or_dangling_realizations_are_refused`, with eight incompatible pairs and one dangling record;
  - `meaning_phases_never_name_machine_scalars_or_read_realizations`, the guard;
  - `a_target_that_cannot_lay_out_a_realization_is_refused`.
- `representation_classifier::sum_layout_tests::target_signing_checks_the_meaning_representation_binding`:
  - an I64 identity function signs and classifies to `LirType::I64` under no record, an `I64` record and a `MachineI64` record;
  - under `Bool`, `Pointer` or `I32` records it passes every meaning phase and is refused at target signing with
    `ClassificationError::Realization(Incompatible)`.

## 3. Measurements

**PAUSE REPORT.** The session was stopped to save usage. Everything below is run here, indicative only.

- **Builds.**
  - Baseline: `cargo test --locked --lib --no-run` passes, 4m21s cold, 68 warnings, 4,650 tests (37 ignored).
  - Split: passes, 3m56s, 68 warnings, 4,656 tests (37 ignored). The only test-list difference is the six new tests.
  - `cargo check --locked --all-features --lib --tests --examples` on the split passes. That compiles the feature-gated readers;
    it does not run them.
- **Targeted run** (split): 35 of 35 pass. These are every test changed or added that runs without features: the
  `structure_graph::realization_tests` (5), `target_signing_checks_the_meaning_representation_binding`, the C469 and stage 8a
  equivalence tests, the P0 nominal and raw-carrier tests, `production_derivation_signs_every_reachable_node`, the managed-sum
  capture tests, and the MonoCat phase guard.
- **Full runs, stopped part-way.** Both ran concurrently on 4 cores and were stopped at about 260 tests each. The early
  `backend_regression::native_jit::…::cuts_r3` tests run for many minutes each in a debug build.

  | Run | ok | FAILED | ignored |
  |---|---|---|---|
  | Baseline (partial) | 251 | 1 | 8 |
  | Split (partial) | 250 | 1 | 8 |

  - The same test fails in both: `compiler::backend_regression::cap_attrib::diagnostic_meter_shapes_fit_all_families_without_armed_storage_growth`.
    It predates the split.
  - No outcome differs on the tests both runs reached.
- **NOT RUN.**
  - The remaining roughly 4,390 library tests, before and after.
  - The feature-gated tests: the reassociation `Leaf` tests, `vector_i64::unsupported_element_application_is_rejected`, and the
    planning cache, fingerprint and option-fusion tests. Their build was started and then stopped.
- **To finish.** Run the following before and after, then compare per test. Also run them with
  `--features heap-vector-pilot,laminar-matroid-pilot`, filtered to `reassociation`, `optimizer_fingerprint`, `planning_cache`,
  `option_fusion` and `vector_`.

  ```
  cargo test --locked --lib
  ```

- **Unreviewed.** No independent review of the change has been done.

Also stale: `docs/compiler/semantic-conformance-v1.md:130` lists the node kinds without `Carrier`. I did not edit the owner's
conformance record.

## 4. What the split makes possible

1. **Rewriting by meaning before choosing a target** (INFERENCE, with the remaining step PROPOSED).
   - **Already target-free.** The law-side checks a rewrite needs now read meaning only:
     - the reassociation carrier check (`src/compiler/reassociation.rs:465-477`);
     - the signature comparison (`:358-379`);
     - the models' sort mappings (`src/compiler/evidence.rs:104-113`, which now point at value spaces);
     - option fusion's triviality test.
   - **Still target-bound.** The optimizer's entry demands a `PhysicalPlanningContext` for one reason: it ranks candidates by
     physical cost and fingerprint (`src/compiler/categorical_egraph.rs:614-618, 831-841`).
   - **The step.** Split `optimize_enabled` into a target-free saturation and law phase over `StructureGraph` meaning, and a later
     target-bound selection phase that reads realizations after signing. The guard test can then add `categorical_egraph.rs`'s
     saturation module to its list.
2. **Several representations of one value space.**
   - **Done here.** The integers already have two (`I64`, `MachineI64`), both accepted by the law check and classified identically
     (`target_signing_checks_the_meaning_representation_binding`). This is TARGET-SEM-001's "one semantic value space may admit
     multiple explicit representations" (`docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md:257`), made true for one
     value space.
   - **Next** (PROPOSED): a packed Bool (`I8`), a 32-bit-index carrier, or a niche-tagged sum. Each needs one `realizes` row, one
     classifier arm and one layout. The meaning phases do not change.
3. **A clean seam for MasterGraph (R6).** A model's sort mapping now names value spaces only, so a MasterGraph model can be
   compared with a compiler model without a representation in the way (INFERENCE).
4. **An enforced boundary.** Before, any phase could branch on `Pointer` or `MachineI64`. Now the guard test fails if a listed
   meaning phase names `MachineScalar` or reads a realization. Signing fails if a record cannot store its value space.

## 5. What remains mixed

SOURCE (split) unless marked:
1. **The optimizer still needs a target first** (`src/compiler/categorical_egraph.rs:614-618`); see 4.1. The planning cache sizes
   scalars by realization before signing has run (`src/compiler/planning_cache.rs:483-491`). The bindings it reads are the ones
   signing checks later, but nothing checks them at optimization entry. PROPOSED: call `validate_realizations` at the start of
   target-bound optimization too.
2. **The candidate fingerprint mixes on purpose.** `fingerprint_candidate` and `fingerprint_structure`
   (`src/compiler/optimizer_fingerprint.rs:195-216, 302-309, 404-415`) write the realization's machine tag beside the value-space
   structure. I kept the bytes identical to base, so cached or pinned fingerprints do not move. The model fingerprint used by
   reassociation evidence (`src/compiler/reassociation.rs:394-420`) is built from these structure fingerprints. So a law's
   *evidence identity* still changes with its carrier's realization, even though its *authorization* no longer does. PROPOSED:
   split into a meaning fingerprint (for models and evidence) and a planning fingerprint (meaning plus realizations plus target).
3. **Structural nodes have no realization record.**
   - `Closure` becomes `EnvironmentRef` with a managed environment in the classifier
     (`src/compiler/representation_classifier.rs:1598-1604`) and a callable pair in the planning cache.
   - `Product` becomes a flattened aggregate.
   - `Sum` becomes an `I8`-tagged, region-padded binary layout (`:1693-1760`).

   These choices are fixed by node kind, so a second representation of a sum or a closure has no place to be recorded yet.
4. **Carrier meaning lives in side tables.** `Carrier` has no payload. Its constructor and arguments sit in `carrier_applications`,
   and P0 nominality in `p0_i64_sequence_materializations`, both keyed by node. PROPOSED: `Carrier { constructor, arguments }` in
   the node itself.
5. **One container, two tables.** The realization table rides inside `StructureGraph` through every semantic phase. It is separated
   by `pub(crate)` visibility, a narrow API and the guard test, not by typestate. The P0 private route reads it only to refuse any
   record (`src/compiler/private_p0_s1/semantic.rs:1313-1318`). PROPOSED: move the table out of `MonoCatArtifact` and attach it at
   target signing, so a semantic phase cannot even name it.
6. **Two meaning tables.** `StructureGraph.nodes` (Unit, Closure, I64, Bool, Carrier, Product, Sum) and
   `CallableSignatureTable.objects` (`SemanticObject`: Unit, I64, Bool, Callable, Product, Sum; `src/pcg/callable_signature.rs:19-27`)
   describe the same value spaces twice. `node_signatures` and `node_semantic_signatures` (`src/pcg/module.rs:40-45`) point into
   them in parallel. Merging them is the natural next step (PROPOSED), and R1's fingerprints would make it cheap.
7. **An inherited inconsistency, now visible.** The fixed `I64` realization lays out as (8, 8) in the planning cache, but the
   classifier stores both `I64` and `MachineI64` as the target's `machine_i64` representation
   (`src/compiler/representation_classifier.rs:1615-1620`, `src/structure_graph.rs:73-88`). On the bootstrap targets the two
   coincide. I preserved both behaviours; the split makes the difference a named pair of realizations instead of two node kinds.
8. **Carrier ownership in planning.** The planning cache treats a `Carrier` as a trivially owned scalar, as it treated a
   `Scalar(Pointer)` before, although the classifier makes vectors and P0 sequences `Managed`. This is inherited, and now
   attributable to one arm (`src/compiler/planning_cache.rs:483-498`).

## 6. Cost, and what I would do next

- **Cost of this prototype** (run here): 36 changed files (`git diff --stat ff10891`). Most changes are mechanical fixture rewrites.
  The semantic core is `src/structure_graph.rs` plus about 120 lines across eight readers.
- **Next, in order** (PROPOSED):
  1. a meaning fingerprint beside the planning fingerprint (5.2);
  2. the realization check at optimization entry (5.1);
  3. moving the realization table out of the semantic typestates (5.5);
  4. `Carrier { constructor, arguments }` (5.4);
  5. merging `SemanticObject` into the value-space table (5.6);
  6. then the target-free rewrite phase (4.1).

  Each is one to three packets on the owner's process. The review's estimate of 4–8 packets for R5 holds if the fixture rewrites
  are scripted, as here.
