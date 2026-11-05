# First native run through the public route: a throwaway spike

Branch `cloud/first-native-run-spike-1`, built from `mainline/w1-fnd` at `ff1089143f3911c6c7572c4713630d53f6a5fee1`. Nothing here is meant to
be merged. Toolchain: `rustc 1.97.0 (2d8144b78 2026-07-07)`, `cargo 1.97.0`, `stable-x86_64-unknown-linux-gnu`, debug builds. These runs are
indicative only; the owner's official measurements use Windows and GNU Rust 1.96.1.

Labels: SOURCE (a file and its lines, or a run on this branch, marked "run here"), INFERENCE, PROPOSED.

## 1. The result in plain words

**Yes: all three programs now compile and run natively through Loom's public route.** Every result matches the LIR interpreter running the
same published LIR (SOURCE, run here: `tests/first_native_run.rs`, 4 of 4 tests pass).

| Program | Native results through the public route | LIR interpreter |
|---|---|---|
| `constant.loom` | 42 | agrees |
| `product.loom` | (41, true) gives (42, false); (−1, false) gives (0, true); (`i64::MAX`, false) gives (`i64::MIN`, true) | agrees |
| `scalar.loom` | 20 gives 41; 0 gives 1; `i64::MAX` gives −1 (wrapping addition) | agrees |

- **The route was the public one, end to end.** The test links the library as it is built without `cfg(test)`, so no test-only path was
  reachable. The stages were:
  - linking;
  - EffectAudit, unchanged;
  - a spike usage audit, new;
  - the O0 ("original retained") optimization boundary;
  - target signing;
  - representation classification;
  - SSA lowering to LIR;
  - LIR validation;
  - storage legalization;
  - the Cranelift JIT;
  - native calls.
- **Every call ended clean.** The runtime reported no live objects and no live roots afterwards.
- **The one-step entry works too.** `CompilerPipeline::compile_jit(program)`, which composes those stages, succeeds for each program. Its
  optimization disposition is `DisabledPassThrough`, the O0 boundary.

**What it took.** Nothing on the way was weakened, skipped or faked:
1. **A minimal usage audit.** It covers one narrow profile and refuses everything else with a named reason (section 3).
2. **A public O0 boundary,** built only from the existing pass-through pieces of the disabled optimizer.
3. **One missing piece of semantic information.** The published per-node semantic table leaves out every node inside a closure body, so the
   spike records those nodes' verdicts when semantic types are derived.
4. **A rule for one shape of call.** Loom compiles `let` as a closure applied at once, so `scalar.loom` needed a rule for a closed,
   non-recursive call (`Eval`).
5. **A lowering for Boolean `not`.** It was missing entirely: the SSA lowerer had no rule for it, and LIR has no Boolean-negation or
   Boolean-constant instruction. The spike lowers `not b` as "if `b` then false else true", using blocks and a join
   (`src/compiler/ssa_lowerer.rs:5633-5713`). Every LIR, ownership and native check still runs on the result.

About 870 lines were added in `src/`: a 513-line audit, 108 lines of pipeline wiring, an 80-line lowering, and small accessors. A 295-line
integration test was added too (section 5).

## 2. What the usage audit must check

**The phase boundary** (SOURCE: `docs/compiler/USAGE_LINEARITY_AUDIT.md:17-40`). The audit takes `EffectAuditedMonoCatProgram` and publishes
`UsageAuditedMonoCatProgram`, the final target-independent operational authority. Nothing physical may run before it publishes.

**Its inputs** (SOURCE, the same document, lines 44-88):
- the EffectAudited authority;
- `CallableTopology`, which records closure constructions, capture paths, calls, iterations and recursion groups;
- `CallableProtocolRequirement`, which records invocation multiplicity, environment consumption, capture modes, lifetime, escape policy, and
  required-Duplicable and required-Discardable flags;
- `CallableEntrySignature`;
- the finite `SemanticObject` value spaces: Unit, I64, Bool, Callable, Product and Sum.

**Where those inputs are prepared.** Most of them are prepared by `src/compiler/callable_materialization.rs` and the 166-file
`src/compiler/callable_materialization/usage_linearity_handoff_v5/`. For these three programs, the spike needed none of the V5 handoff
(SOURCE: its imports, `src/compiler/usage_linearity_spike.rs:31-40`). It used only `CallableTopology`, the value-space table and the semantic
derivation. INFERENCE: the handoff serves the general audit's callable and lineage duties, not this narrow profile.

**What the four classes mean for it** (SOURCE: lines 161-237; spec TARGET-EFFECT-004).

| Duplicable | Discardable | Class | What every reachable path must do |
|---|---|---|---|
| yes | yes | unrestricted | zero or more uses |
| no | yes | affine | at most one consumption |
| yes | no | relevant | at least one use |
| no | no | linear | exactly one consumption |

- **Where capabilities come from.** Unit, I64 and Bool are unrestricted by a built-in registry. That is language authority, not machine
  layout.
- **Composite value spaces.** A product or sum is the meet of its parts: it has a capability only if every part has it.
- **Callables.** A callable follows its own contract (section 6 of the document): its intrinsic capability is the meet of its captures.
- **Fail closed.** Unknown, cyclic or empty structure is refused.

**What it must establish beyond capabilities** (sections 4-9):
- **Obligations.** An obligation record and a value lineage for every value, with path-sensitive states: no duplicate without authority, no
  abandoned relevant or linear value, no use after consume.
- **Borrows.** Borrow roots and promotion.
- **Calls.** Calls, captures and callable contracts.
- **Branches.** Branch-local states and joins.
- **Loops.** Loop-backedge plans for `OptionMap`, `VectorMap` and `Iterate`.
- **One explicit rule for every `MonoCatNode` kind,** with no wildcard (section 9).

**What it must publish** (section 10): independently reconstructed, canonical evidence, a `UsageAuditEvidenceManifestIdentity` and a
`UsageAuditedProgramIdentity`, with the structured rejections of section 12.

**Profile results are allowed.** The owner's amendment D1103-T1 allows a named, versioned coverage profile to publish a result qualified to
that profile only (`docs/roadmaps/LOOM_DECISIONS_2026-11-03.md:59-69`). The spike follows that shape: its result is qualified to
`spike.usage.unrestricted-first-order.v0` and to nothing else.

## 3. What the spike covers and refuses

The spike is `src/compiler/usage_linearity_spike.rs`, 513 lines.

**The profile.** Every value is unrestricted, and every callable is a `Curry` that captures by value, from an environment that is itself
unrestricted. The only calls allowed are closed, non-recursive `Eval`s of such callables. There is no recursion, no loop and no branch.

**Why that profile needs no path-sensitive state** (INFERENCE). When every value is unrestricted, any number of uses is authorized, zero
included. So no use can be an unauthorized duplicate, no abandoned value can be an undischarged obligation, and no use can follow a
consumption that forbids it. What the audit must still prove is that every value really is unrestricted, from semantic authority, and that
no node falls outside the profile.

**What the spike checks:**
1. **Topology** (lines 204-300).
   - every call site is a closed, non-empty indirect call; direct calls, recursive calls and open calls are refused;
   - no iterations, traversals or recursive groups;
   - every callable construction is a `Curry`, with by-value captures only;
   - every `Curry` captures from an unrestricted environment, and a callable value is admitted only after this check.
2. **Value-space capabilities** (lines 114-200). These follow the contract's §3.2 rules: Unit, I64 and Bool through the builtin-v1 rule
   identities, then structural meets. Empty products and empty sums are refused, and so are cycles.
3. **Every node's input and output are unrestricted.**
   - **The source of the verdicts.** They come from the full semantic types, closure environments included, which `derive` now records
     (`src/compiler/semantic_signature.rs:1345-1355`, rule at `:3159-3195`).
   - **Where published value spaces exist,** they must agree with those verdicts.
4. **An explicit rule for all 26 node kinds,** with no wildcard (lines 396-497).
   - **Admitted, ten kinds:** Identity, Compose, Fanout (it duplicates its input), Fst and Snd (they discard a sibling), Unit and Constant
     (they discard their input), Curry and Eval. Primitives are admitted only for `I64AddWrapping` and `BoolNot`.
   - **The `Eval` rule.** The call site must be in the topology, and the callee's protocol requirement must exist. If the protocol allows at
     most one invocation, the callable must be a `Curry` with exactly one parent in the graph. Parents are counted over every node and every
     definition root (lines 303-355).
   - **Refused, sixteen kinds, each with a reason:** Inl, Inr, Case, Select, If, EvidenceOperation, Uncurry, ApplyStatic, Fix,
     CurrentClosure, TailRec, Iterate, CaptureAccess, Drop, RcInc and Metadata.

**The negative controls held** (SOURCE, run here):

| Program | Refusal |
|---|---|
| `fn{main,{x},if{eq{x,0},1,2}}` | `UnsupportedNode` (Select/If: branch-local states and joins are not covered) |
| `fn{main,{x},helper{x}}` plus a helper | `TopologyOutsideProfile` (a callable construction other than `Curry`: the reference to `helper`) |
| `fn{main,{x},add{x,1}}` | `UnsupportedPrimitive` (`I64AddChecked`) |

**Wiring** (`src/compiler/pipeline.rs:762-845`).
- **New public steps.** `CompilerPipeline::audit_usage` and `lower_usage_audited`.
- **`lower_to_lir`, and therefore `compile_jit`, now runs EffectAudit, then the spike.** A refused program stops exactly as before, with
  `UsageLinearityAuditUnavailable` and its EffectAudited result retained.
- **An admitted program continues** through `retain_original_for_target`, the O0 boundary
  (`src/compiler/categorical_egraph.rs:510-524`). That boundary runs the disabled optimizer's pass-through and its callable-topology
  preservation check.
- **Signing, classification and lowering then run** exactly as the test route runs them.
- **Optimization requests are refused.** If a session asks for categorical optimization, the public route refuses rather than skipping it.

## 4. Every check met on the way

| Check | constant | product | scalar |
|---|---|---|---|
| Link, `Linker::link_unclassified` | pass | pass | pass |
| EffectAudit: components, bindings | pass (1, 1) | pass (3, 3) | pass (3, 3) |
| Spike usage audit | pass (1 node) | pass (13 nodes, 3 definitions) | pass (15 nodes, 3 definitions, 1 call) |
| O0 boundary, callable-topology preservation | pass | pass | pass |
| Target signing, `validate_signing_artifact` | pass | pass | pass |
| Representation classification | pass | pass | pass |
| SSA lowering | pass (1 LIR function) | pass (4), after adding `not` | pass (3) |
| LIR interpreter on the published LIR | 42 | agrees with native | agrees with native |
| LIR validation (ownership validation) | pass | pass | pass |
| Storage legalization | pass | pass | pass |
| JIT compile, retained-authority check | pass | pass | pass |
| Native calls | `[I64(42)]` | `[I64(42), Bool(false)]`, `[I64(0), Bool(true)]`, `[I64(MIN), Bool(true)]` | `[I64(41)]`, `[I64(1)]`, `[I64(-1)]` |
| Runtime after the calls | 0 live objects, 0 live roots | the same | the same |
| One-step `compile_jit(program)` | pass | pass | pass |

Two steps first failed and were then implemented, in the order met:
1. **The usage audit refused `product.loom`,** first because a closure captures `x`, then because closure-body nodes had no semantic types.
   Both were implemented: the capture rule and recorded verdicts.
2. **SSA lowering stopped at `not`** (`UnsupportedMorphism`). The lowering was implemented.

One step failed in my own test harness:
- **The first native call of `product.loom` failed** with "safe scalar invocation does not expose FunctionRef". `main` is curried: its first
  stage returns a closure. The test now applies one argument per stage (`invoke_closure`, then `invoke`). That is the host's calling
  convention for a curried `main`, not a compiler check.

Three things the run revealed (SOURCE, run here):
- **Multi-parameter functions are curried.** `fn{main,{x,b},…}` became an initializer that builds closure 1, which builds closure 2,
  capturing `x`.
- **`let` becomes an immediately applied closure** (`CatEval` of `CatCurry`). The spike admits it only as a closed, single-use call.
- **Closure-body nodes have no published semantic signature.** `build_callable_signatures` skips every node whose type contains an
  environment (`src/compiler/semantic_signature.rs:3017`). A real usage audit needs those types, so they must be published.
  Re-deriving them after callable materialization fails, because the environment's physical layout changes; the spike observed
  "semantic value has 1 fields but concrete structure has 2".

## 5. What changed on the branch

| File | Change |
|---|---|
| `src/compiler/usage_linearity_spike.rs` (new, 513 lines) | the spike audit |
| `src/compiler/pipeline.rs` | `UsageAuditedCompilation`, `UsageAuditRefusal`, `audit_usage`, `lower_usage_audited`, `lower_to_lir` wired; classifier and lowerer imports no longer test-only |
| `src/compiler/categorical_egraph.rs` | `retain_original_for_target`, the public O0 boundary |
| `src/compiler/mono_cat_phase.rs` | a non-test opener that still needs the optimizer's private access token |
| `src/compiler/semantic_signature.rs`, `src/pcg/module.rs` | per-node usage verdicts recorded at semantic derivation |
| `src/compiler/ssa_lowerer.rs` | Boolean `not` lowered by branching (lines 5633-5713) |
| `…/finalization/behavior.rs`, `…/behavior/publication.rs` | read-only access to the exact materialized program inside the EffectAudited authority |
| `tests/first_native_run.rs` (new, 295 lines) | the public-route runs, the interpreter cross-check, the one-step entry and the negative controls |

## 6. What a real implementation must add

PROPOSED, with sizes as INFERENCE from the specification and this spike:
1. **The rest of the usage audit** (`USAGE_LINEARITY_AUDIT.md` sections 4-12):
   - obligations, lineages and path states for affine, relevant and linear values;
   - borrow roots and promotion;
   - full callable contracts, including protocol guarantees and invocation multiplicity;
   - branches and joins, and loop plans;
   - rules for the 16 refused node kinds;
   - independent reconstruction, canonical evidence bytes, the two identities, resource bounds and every structured rejection.

   This is many times the spike's 513 lines.
2. **Published semantic types for closure-body nodes**, in place of the spike's verdict side table.
3. **The full call contract.** The spike covers one shape: an `Eval` of a closed, non-recursive, capture-by-value callee, used once when
   the protocol allows at most one invocation. Still refused: direct static calls (`ApplyStatic`, and references to other definitions),
   recursion, open indirect calls, and repeated invocation of closures whose environment is consumed.
4. **Boolean lowering, decided properly.**
   - **`not`.** The spike's branch-based version costs a branch for every `not`.
   - **`and` and `or`.** Both exist as primitives (`src/pcg/primitive.rs:32-33`) and have no lowering either. SOURCE: no match in
     `ssa_lowerer.rs`.
   - **The choice.** A Boolean instruction and constant in LIR would be one native operation each, but must be carried through the
     validators, interpreter, legalizer and Cranelift emitter. Branches need no new LIR.
5. **A sealed `UsageAuditedMonoCatProgram` typestate,** with the profile and its version bound, in place of the spike's wrapper.
6. **The public O0 boundary as a reviewed contract.** The spike's version reuses the existing pass-through and its topology check.

## 7. Caveats

- **The spike clones the materialized program** that the EffectAudited authority retains, to hand it onward. The clone is the same program,
  read from the owned, immutable artifact. A real implementation should consume it instead.
- **`lower_to_lir`'s behaviour changed for programs inside the profile.** Library tests that expect every program to stop are listed in
  section 8 if they were run.
- **The `not` lowering is a spike.** Its correctness here rests on the LIR and ownership validators, the interpreter agreeing on 3 inputs,
  and native results on 3 inputs. It has no dedicated tests.
- **These are debug-build runs on Linux,** not the owner's setup.

## 8. Library tests on this branch (partial; stopped for credits)

**Partial results only** (SOURCE, run here: `cargo test --locked --lib`, then the test binary run directly). The runs were stopped early
because credits ran out.

**The `cfg(test)` build.** It first failed on a deliberate guard: `i2p_private_candidate.rs:7636` destructures `MonoCatModule` exhaustively.
It compiles once the new field gets the same preservation check as `node_semantic_signatures` (commit `0591133`).

**Selected filters, run serially** (`compiler::pipeline::`, `guarded_match`, `release_source_architecture`, `semantic_signature`,
`mono_cat_phase`, `categorical_egraph::tests`, `ssa_lowerer::`, `g080_f02`). 66 passed and 3 failed before the run was stopped:
- `compiler::pipeline::tests::production_lir_request_returns_completed_effect_audit`
- `compiler::pipeline::tests::production_backend_and_jit_requests_cannot_bypass_usage_linearity`
- `compiler::pipeline::tests::private_v5_usage_shadow_preserves_effect_audit_and_cutoff_authority`

These three are expected (INFERENCE from their names): they assert the old rule that production never publishes LIR before UsageLinearity,
which this spike deliberately changes for its profile. They were not edited.

**Two I2PA accounting tests failed in a broader run:**
- `i2pa_complete_required_origin_compositional_validation_prepares_and_restores_source` expected 45,702,353 source canonical bytes and got
  43,848,889 (`i2p_capacity_diagnostic.rs:999`);
- `i2pa_acquisition_common_restoration_after_preparatory_denial` expected a `ResourceLimitExceeded` failure that did not come
  (`i2p_dimension_acquisition.rs:1270`).

**Not settled: whether these two predate the spike.** The spike changes no canonical encoding, so a platform or toolchain difference is
possible. For example, temp-path lengths differ between Linux and Windows (INFERENCE). A baseline build of `ff10891` to settle this was
started and then stopped, so it is **NOT RUN**.

**A separate crash.** The same broader run (with `--test-threads 2` and the I2PA filter) aborted with a stack overflow in an unnamed test
thread. Whether that predates the spike is also **NOT RUN**.

## 9. Continuation: what to do next

1. **Settle the two I2PA failures and the stack overflow.** Build the baseline: `git archive ff10891` into a scratch directory, then
   `cargo test --locked --lib --no-run`. Then run, on the baseline and on this branch:
   - the two I2PA tests by name;
   - the I2PA group with `--test-threads 1`.

   If the baseline fails the same way, the cause is the environment, not the spike.
2. **Finish the selected library run** with `--test-threads 1`, and list every failure with its reason.
3. **Add dedicated tests for the `not` lowering,** covering true and false, and the interpreter and native results.
4. **Then, for a real implementation,** follow section 6, in this order:
   1. publish the semantic types for closure bodies;
   2. a sealed `UsageAuditedMonoCatProgram` with profile binding;
   3. evidence identities and independent reconstruction;
   4. Boolean lowering, decided properly;
   5. widen the profile: branches (`If`), direct calls, then affine and linear values.

**Branch state:**
- Branch: `cloud/first-native-run-spike-1`.
- Commits: `2f2bb8a`, `deacef0`, `45f208a`, `d8b57ad` and `0591133`, plus the report commits.
- Reproduce with `cargo test --locked --test first_native_run -- --nocapture --test-threads 1`; 4 of 4 tests pass.
