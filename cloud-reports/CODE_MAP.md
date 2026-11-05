# Loom code map against the owner's thesis

Snapshot: `mainline/w1-fnd` at `ff10891`. Nothing was built or run. "Status" is judged from reading the code and from counting `#[test]` attributes. Test counts say how many tests exist, not how many pass. Line counts are `wc -l` over `.rs` files and include the in-tree test modules, which are large here. Totals: `src/` has 766 `.rs` files and 645,056 lines. The two path-dependency crates under `tools/` add another ~91k lines.

Status key: **specified** = design documents only; **partly built** = types and passes exist but are not wired end to end, or only cover a narrow profile; **working** = wired into the production driver and covered by tests.

## 1. Mathematical meaning (value spaces, sorts, theories, models, laws)

| Area | Files / lines / tests | Status |
|---|---|---|
| Compiler-side semantics: `src/compiler/semantic_signature.rs` (+dir), `evidence.rs`, `primitive_semantics.rs`, `categorical_elaboration.rs` (+dir), `dictionary.rs`, `monomorphization.rs`, `src/structure_graph.rs` | ~16 files, 16,723 lines, 119 tests | partly built |
| MasterGraph: `tools/master_graph_types/` (theory, model, extension, reduct, monoid, evidence, snapshot, transaction) | 38 files, 31,873 lines, 194 tests | partly built, standalone |
| Lean import: `tools/lean_transpiler/` (m1–m5, g3 check/translate/reduce) | 63 files, 59,096 lines, 241 tests | partly built, reached only from tests |
| Docs: `docs/compiler/semantic-*.md`, `LOOM_SORTS_AND_PARTIAL_THEORIES_v0.1*.md`, `LOCAL_STATIC_ALGEBRA_*`, `GENERIC_VALUE_SPACE_SUBSTITUTION_SPEC.md`, `SEMANTIC_IDENTITY_SUBSTRATE_SPEC.md`, `mastergraph-*.md`, `lean-*.md`, `docs/specifications/02_core_semantics.md`, `03_structure_relation.md`, ADR 005 | 24 files, 7,392 lines | — |

In the compiler, the semantic universe is small. `SemanticObject` has six cases: Unit, I64, Bool, Callable, Product, Sum (`src/pcg/callable_signature.rs:20-27`). A theory law is a name and nothing else (`src/compiler/evidence.rs:61-65`), and `AlgebraicTheory` stores sorts as a bare `sort_count: u16` (`evidence.rs:68-73`). The richer theory/model/extension machinery lives in `tools/master_graph_types`. Its `MasterGraphSnapshot` is real (`tools/master_graph_types/src/snapshot.rs:82-99`), but the legacy node enum is still `MasterGraphNode::Dummy` (`tools/master_graph_types/src/lib.rs:132-134`). The compiler uses the crate in exactly one place, a test-only SHA-256 helper (`src/compiler/private_p0_s1/tests/gq_vertical_slice_receiver/wire.rs:20`). One doc is out of date: `docs/compiler/mastergraph-schema-v1.md:11-14` still calls the crate a placeholder with a `()` graph alias.

## 2. Operational and resource permissions (effects, totality/failure, usage lattice)

| Area | Files / lines / tests | Status |
|---|---|---|
| Effect audit: `src/compiler/effect_audit.rs`, `effect_preparation.rs`, `effect_resolution.rs` (+46-file dir), `effect_control.rs`, `effect_scc.rs`, `effect_structure*.rs`, `hidden_environment_effect.rs` | 56 files, 72,112 lines, 782 tests | **working** (production driver ends here) |
| Callable materialization: `src/compiler/callable_materialization.rs` + dir | 170 files, 181,653 lines, 1,117 tests | working up to the usage-linearity handoff |
| …of which `callable_materialization/usage_linearity_handoff_v5/` | 166 files, 160,876 lines (~25% of `src/`) | partly built (inputs for an audit that does not exist yet) |
| Usage lattice (Duplicable/Discardable, four classes) | 0 occurrences of `Duplicable` in `src/` | **specified only** |
| Docs: `docs/compiler/EFFECT_AUDIT_*.md`, `USAGE_LINEARITY_*.md`, `CALLABLE_MATERIALIZATION_*.md`, `DECLARED_RECURSION_*.md`, ADR 006 | 33 files, 15,972 lines | — |

The effect side has a real semantic algebra. Effect identities are composed with `Seq/Choice/Repeat/RecursiveScc`. Failure is an ordered expression over backend-neutral identities: `AllocationFailure` is kept deliberately separate from the backend's `OutOfMemory` (`src/compiler/effect_audit.rs:39-46`). Totality is its own enum (`:65-70`), and resource observations explicitly "do not assert stack or heap representation" (`:79-83`). The four-class lattice is defined only in the target spec (`docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md:977-986`). In code, the nearest things are interface requirements that are explicitly *not* the duplicable/discardable result (`src/pcg/callable_topology.rs:11-50`, comment at `:42-43`), and a four-valued `OwnershipConvention` (Trivial/Borrowed/Consumed/Produced) carried on semantic signatures (`src/pcg/callable_signature.rs:7-12, 30-36`).

## 3. Physical representation (layouts, tags, RC headers, ABIs)

| Area | Files / lines / tests | Status |
|---|---|---|
| Representation classifier: `src/compiler/representation_classifier.rs` + dir (sum tag/region layouts, ownership profiles) | 72 files, ~29,900 lines, 737 tests | working, reachable only through the test bypass (§5.1) |
| Target/layout/lowering: `target_layout.rs`, `vector_element_layout.rs`, `storage_legalizer.rs` (+dir), `ssa_lowerer.rs` (+dir), `runtime_contract.rs` | 18,736 lines, 76 tests | working, same caveat |
| LIR + ownership/RC validator + reference interpreter: `src/lir/` | 98 files, 87,509 lines, 602 tests | working |
| Native: `src/codegen/` (Cranelift JIT, ABI, emission validation) | 38 files, 33,230 lines, 152 tests | working, same caveat |
| Vector families: `src/compiler/vector_*.rs`, `managed_vector_trace.rs`, `heap_traversal.rs` | ~20k lines | working for a fixed profile set |
| Docs: `docs/compiler/vector-*.md`, `RUNTIME_FFI_SPEC.md`, `LIR_REFERENCE_INTERPRETER_CONTRACT.md`, `docs/specifications/05_runtime_primitives.md`, ADR 002 | 12 files, 2,418 lines | — |

This is the most mature dimension by volume of tests. RC retain/release discipline is checked after lowering by `src/lir/ownership_validator.rs` (11,016 lines, plus a 25-file directory).

## 4. Graph form (programs are graphs, not trees)

| Area | Files / lines / tests | Status |
|---|---|---|
| Phase graphs: `src/pcg/arena.rs` (`SurfaceGraph` :35, `BoundGraph` :103, `CatGraph` :172, `MonoCatGraph` :286, `FunctionBody` :353), node enums `surface_node.rs`, `bound_node.rs`, `cat_node.rs`, `mono_cat_node.rs` | 23 files, 9,548 lines, 38 tests | working, but tree-shaped (§5.5) |
| Parser: `src/parser/` | 4 files, 1,970 lines, 21 tests | working |
| E-graph: `src/egraph/` (egg-based `typed_pilot.rs`), `src/compiler/categorical_egraph.rs` | 5 files, 5,646 lines | partly built (pilot) |
| Sealed phase typestates: `src/compiler/mono_cat_phase.rs`, `pipeline.rs` | 2,364 lines | working |
| RepresentationGraph / SRE / LoomLab: `src/loomlab/` (`representation/graph.rs`, `tsp/`, `sre_*`, `experiment/`) | 117 files, 62,881 lines, 433 tests | partly built (exact-TSP experiments) |
| Docs: `docs/compiler/pipeline-typestate-v1.0.md`, `docs/specifications/04_compilation_pipeline.md`, `09_sre.md`, `10_loomlab.md` (5,157 lines alone) | 4 files, 7,158 lines | — |

Also test-heavy and outside the four areas: `src/compiler/private_p0_s1/` (59 files, 44,324 lines, 508 tests; it holds the Lean→LIR bridges) and `src/compiler/backend_regression/` (19 files, 23,930 lines, 303 tests).

## 5. Five places where code and thesis most clearly meet or diverge

### 5.1 Diverges: the production pipeline stops before the operational check that physical lowering needs
`CompilerPipeline::lower_to_lir` runs the effect audit and then always returns `UsageLinearityAuditUnavailable` (`src/compiler/pipeline.rs:736-742`; variant at `:295`). Code generation only works through a `#[cfg(test)]` path, `lower_to_lir_for_backend_regression` (`pipeline.rs:744-779`). That path goes from callable materialization straight to the optimizer, target signing, classification and SSA lowering, and it **skips the effect audit**. So no sealed boundary yet separates operational permission from physical representation. The physical layer (~170k lines, §3) is exercised only through a route that bypasses the operational layer. The four-class lattice that should sit between them exists only in the spec (`TARGET_SPEC_v0.5.0-review.2.md:977-986, 1886`). Meanwhile 160k lines of handoff code (`usage_linearity_handoff_v5/`) prepare inputs for an audit that has not been written.

### 5.2 Matches: sealed phase boundaries are enforced in the type system
Each MonoCat stage is a distinct opaque type: `MonomorphizedMonoCatProgram` → `EvidenceErasedMonoCatProgram` → `SemanticallyTypedMonoCatProgram` → `CallableMaterializedMonoCatProgram` (`src/compiler/mono_cat_phase.rs:68, 100, 144, 208`). Only the earliest stage has a public `from_parts` (`:85`). A test reads the module's own source and fails if any constructor that would skip a stage comes back (`:315-335`). The effect-audit driver is the only production route through these stages (`src/compiler/pipeline.rs:202-252`). This is the thesis's "independently checked at sealed phase boundaries" in working form.

### 5.3 Diverges: meaning and physical representation share one type enum
`StructureGraph`, the structure table that travels with every MonoCat program, puts semantic constructors (Unit, Product, Sum) and machine scalars (`I8`…`I128`, `F32`, `F64`, `Pointer`, and a `MachineI64` "used for tests and default mappings currently") in one enum (`src/structure_graph.rs:6-30`). The file itself works around the mix: a side table "prevents a parameterized carrier from being confused with another pointer-shaped value" (`:41-48`). Laws are bare names (`src/compiler/evidence.rs:61-65`). The richer value-space, theory and model layer is in MasterGraph, which the compiler does not use (§1). The categorical optimizer also requires an exact physical planning context before it rewrites (`src/compiler/categorical_egraph.rs:613-618`), so semantic rewriting is already bound to a target. This is the clearest gap with "meaning kept strictly separate from representation" (spec `TARGET-SEM-001`, line 253).

### 5.4 Matches: optimizer evidence explicitly binds all three dimensions
`OperationalReassociationEvidence` (`src/compiler/reassociation.rs:111-128`) carries:
- a semantic law and its evidence (`associativity_law: LawId`, `associativity_evidence`, `evidence_policy`);
- separate operational behaviors (status, trap, allocation, ownership: enums at `:62-85`);
- the physical binding (`representation`, `target: TargetLayoutFingerprint`).

The floating-point policy is checked field by field (`:87-109`). The callable signature table follows the same pattern, keeping the semantic signature and its ABI as separate fields of `Resolved { semantic, abi }` (`src/pcg/callable_signature.rs:44-56`). This is the "explicitly bound" part of the thesis, done well.

### 5.5 Diverges (partly): the compiler's "graphs" are trees in arenas; the real graphs are elsewhere and disconnected
`SurfaceGraph`, `BoundGraph` and `CatGraph` are `PrimaryMap` arenas with ID edges (`src/pcg/arena.rs:35-44, 103-112, 172-...`). Binding deliberately re-enters every occurrence and never shares nodes: "lexical environments rule out a global SurfaceId memo" (`src/pcg/phases/binding.rs:446-447`), and the comment that DAG memoization would need an environment-aware key (`src/pcg/phases/binding/cp008_stage2_tests.rs:369-372`). So in practice the front end is a tree. Sharing is limited to definition-root references (`arena.rs` `static_definition_roots`) and the SSA CFG. The e-graph is egg-based, but its pilot feeds terms in as `PilotExpr { children: Vec<Self> }` trees (`src/egraph/typed_pilot.rs:136-158`). The structures that really are graphs are `RepresentationGraph`, with incoming/outgoing adjacency and content dedup (`src/loomlab/representation/graph.rs:59-68`), and `MasterGraphSnapshot`. Neither is connected to the compiler: `src/loomlab/` imports nothing from `crate::compiler`, `crate::pcg` or `master_graph_types`, and Lean import reaches the compiler only through test bridges into the LIR interpreter (`src/compiler/private_p0_s1/tests/lean_m1_bridge.rs:1-20`). Thesis points 2 and 3 (one graph substrate powering compiler, LoomLab and SRE) are not yet true in code. Today there are three separate substrates.

## Summary

- **Operational:** the effect, failure and totality half is working. The usage lattice is specified only.
- **Physical:** working, but reachable only through a test-only route.
- **Meaning:** partly built. In the compiler it is thin, and it is mixed with physical scalars. In `tools/` it is rich but disconnected.
- **Graph form:** sealed typestate boundaries are working. Program graphs are trees in arenas. The real graph substrates are not connected to the compiler.
