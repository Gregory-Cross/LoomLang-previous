# Usage lattice prototype (cloud session 6; R4 of the redesign review)

Branch `cloud/usage-lattice-prototype-1`, built from `mainline/w1-fnd` at `ff1089143f3911c6c7572c4713630d53f6a5fee1`. Final code commit:
`01581ba`. Throwaway experiment: nothing is merged, and no check was weakened or skipped. Runs were made here (Linux, Rust 1.97.0, debug
build) and are indicative only.

Labels: SOURCE (repository path and lines), INFERENCE (my reasoning), PROPOSED (my choice or suggestion).

## 0. The result in plain words

- **The lattice is now real code.** The four classes and their order, derivation for every value space and MonoCat construct the compiler
  produces, and one usage summary per definition live in `src/compiler/usage_lattice.rs`. The pass is wired after EffectAudit as
  `EffectAuditedCompilation::audit_usage`. It refuses a value used twice where it may not be duplicated, and one dropped where it may not
  be discarded. Its 12 tests pass.
- **On the repository's 75 `.loom` fixtures:** 45 reach the audit; the other 30 stop earlier, for reasons that have nothing to do with
  this work (12 do not link, 18 fail semantic derivation or effect resolution).
  - **36 of the 45 are accepted.** Every scalar-only, recursive, looping or closure-over-integer program passes.
  - **9 are refused.** All 9 refusals concern **callable values**: closures moved out of a reusable closure, or callable parameters and
    let-bound callables dropped.
  - **One of the 9 refusals is a prototype gap,** not a finding (`returned_callable/SCALAR`, see 3.2), so the genuine findings number
    8.
- **Why callables are refused** (INFERENCE from SOURCE): CallableMaterialization gives every callable protocol the same record:
  `Multiple`, `Borrowed` environment, `required_duplicable = false`, `required_discardable = false`
  (`src/compiler/callable_materialization.rs:675-693`). Read as the specification says (a false guarantee means "not guaranteed",
  `docs/compiler/USAGE_LINEARITY_AUDIT.md:530`), **every callable value is Linear to its clients**. So any program that drops a closure,
  or copies one out of a closure's environment, is refused. The specification names this exact gap as the CM→UL interface checkpoint that
  must come first (`USAGE_LINEARITY_AUDIT.md:89-135`). The prototype measures how much it blocks: about a fifth of the fixtures that reach
  the audit.
- **Nothing else changed behaviour.** The production stop (`UsageLinearityAuditUnavailable`) is untouched, as the contract requires
  (`USAGE_LINEARITY_AUDIT.md:35-38`). The partial full-suite run (about 250 tests; see section 3.3) showed one failure, and that test
  passes when run alone.

## 1. What the specification says

The installed target is `docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.5.0-review.2.md`, abbreviated TS. The implementation contract is
`docs/compiler/USAGE_LINEARITY_AUDIT.md`, abbreviated ULA. All of this section is SOURCE.

### 1.1 The classes and their order

- **Two independent capabilities, Duplicable and Discardable** (TS:975-986, ULA:163-179).

  | Duplicable | Discardable | Class | Obligation on every reachable exit |
  |---|---|---|---|
  | yes | yes | unrestricted | zero or more uses |
  | no | yes | affine | at most one consumption |
  | yes | no | relevant | at least one use |
  | no | no | linear | exactly one consumption |

- **The order.** The class lattice is the product of two Boolean lattices. Recursion is defined as a greatest fixed point "over the finite
  Boolean capability lattice" (TS:1036-1058). So:
  - Linear is the bottom and Unrestricted the top;
  - Affine and Relevant are incomparable;
  - meet is componentwise AND (it combines components), join is componentwise OR.
- **Not capabilities:** physical RC aliasing, pointer size and machine copyability never create Duplicable (TS:803, TS:977, ULA:137-152).

### 1.2 How values and operations get their class

- **Scalars:** Unit, I64 and Bool are Unrestricted by a builtin registry, not by machine representation (ULA:194-209).
- **Products and closed coproducts:** Duplicable or Discardable iff every component, or every alternative, is (TS:1038-1043).
  - The empty product is Unit.
  - The empty coproduct (`Never`) fails closed (ULA:219-222).
- **A callable is a capability boundary** (TS:1045-1048; ULA:481-551).
  - Its exposed class is its protocol's guarantee. Domain and codomain decide nothing.
  - A construction's intrinsic class comes from its captures, and it must satisfy every guarantee its protocol exposes.
- **Recursive value spaces:** the greatest fixed point (TS:1050-1056). The contract defers the solver to W3-LIST-REP (ULA:226-237).
- **Operations: every MonoCat node has an explicit rule, with no wildcard** (ULA:762-810). The required rules include:
  - Fanout analyses both sides;
  - Fst/Snd move the selected component and must dispose of the abandoned sibling;
  - Case/If check each branch and join;
  - Curry moves by-value captures;
  - Eval uses the call-entry transaction;
  - Drop/RcInc/EvidenceOperation are rejected.
- **Definitions:**
  - Parameter modes (Trivial/Borrowed/Consumed) must come from semantic authority, never from the legacy `OwnershipConvention`
    (ULA:65-87).
  - Declared function references are owned values with a static capability (OD-8, `docs/roadmaps/LOOM_UL_DESIGN_DECISIONS_2026-10-04.md:63`).
  - Recursive contracts are checked as a post-fixed point (DB-6, :95).

### 1.3 What the audit must refuse

- The pass sits between EffectAudit and target signing (TS:1431-1433, TS:1529-1545).
- It must validate (TS:1016-1027):
  - exact consumption on every reachable path;
  - no duplication without authority;
  - no implicit discard without authority;
  - no use after consume;
  - plus borrows, joins and loops.
- ULA:920-972 lists 40 structured rejections.

## 2. What was built

All of this section is SOURCE: commits `17aac27`, `b6eaebc`, `25e1418` and `01581ba` on the branch.

| File | Lines | Content |
|---|---|---|
| `src/compiler/usage_lattice.rs` | 1,879 | the lattice, both derivations, the analysis, summaries, refusals |
| `src/compiler/usage_lattice/tests.rs` | 499 | 12 tests, plus the census and two debug dumps (ignored) |
| `src/compiler/pipeline.rs` | +~80 | `usage_report` (:202), `audit_usage` (:225), `UsageAuditedCompilation` (:244), `UsageAuditRefused` |
| `…/finalization/behavior/publication.rs` | +9 | `usage_predecessor`: a read-only view of the exact callable-materialized program that EffectAudit sealed |
| `src/compiler/mod.rs` | +1 | module registration |

### 2.1 The lattice

- `UsageCapability` (:52) and `UsageClass` (:59).
- `le`/`meet`/`join` (:88, :158).
- `UseRange` {min, max} over {0, 1, many}. Its `demand()` maps a use range to the class it needs:
  - a range that may be 0 needs Discardable;
  - a range that may exceed 1 needs Duplicable.

### 2.2 Value-space derivation

- `derive_value_space_capabilities` (:331) computes the greatest fixed point over `SemanticObject`. It uses the builtin registry rule
  identities `loom.usage.builtin-v1.*`, meets for products and sums, and the protocol guarantee for callables. It refuses an empty sum, a
  missing protocol and an unknown object. It is tested on a hand-built recursive `List<I64>` and a `List<affine callable>`.
- `derive_structure_capabilities` (:452) applies the same rules over the structure table (see section 4.1 for why).

### 2.3 The analysis

`audit_module` (:746) runs an abstract interpretation of each MonoCat body:
- Values are trees of atoms, with products expanded, so projections never consume a whole parent.
- Each atom carries its capability and, on each path, a consumption range plus a borrowed flag.
- The node match is exhaustive (`eval`, :1428).

| Construct | Prototype rule |
|---|---|
| Identity, Compose, Metadata | transparent |
| Fanout | both sides add their uses |
| Fst/Snd | select from a known product; on a borrowed environment, a borrowed view |
| Unit, Constant | ignore the input; a literal is Unrestricted; a function reference is Unrestricted (OD-8); a global reference copies the global, so it needs Duplicable |
| Inl/Inr | move the payload |
| Case | consuming elimination |
| Case/If/Select | per-branch ledgers. Branch-local values are checked at the branch end. Outputs move into one join value whose class is the meet of the branches (DB-4) (`join_branches`, :1350) |
| Primitive | consumes its operand |
| Curry/Fix | moves the context into the closure. Intrinsic class is the meet of the captures, checked against the protocol guarantee (:1628) |
| Eval | consumes the arguments and borrows or consumes the callable according to the call site's protocol |
| ApplyStatic/TailRec | checked against the callee's summary; a borrow-only parameter stays with the caller (`apply_static`, :1829) |
| CurrentClosure | a borrowed view, so no self-copy |
| Iterate | borrows the invariant capture prefix and moves the state. Each iteration must consume its fresh state exactly once (:1723) |
| CaptureAccess | a borrowed view |
| Uncurry, EvidenceOperation, Drop, RcInc | refused |

**Summaries.** `DefinitionUsageSummary` (:573) records, for each parameter leaf and capture:
- its class;
- its consumption range;
- its mode: Consumed, Borrowed, Copied or Dropped (R4's four words);
- the result's class.

Whole-program summaries and closure-environment classes are solved together: Kleene iteration, with ranges widened and classes lowered,
capped at 64 rounds, failing closed.

**Refusals.** `UsageRefusal` (:633) has:
- duplicated, discarded, use-after-consume, borrowed-value-consumed;
- protocol guarantee not satisfied, non-duplicable global reference;
- unsupported node, missing authority, value shape without a rule, fixpoint not reached.

### 2.4 Wiring

- `audit_usage` consumes the effect-audited compilation.
- Accepted results carry the profile `loom.usage-lattice-prototype` v1. They are never an unqualified UsageAudited result, which follows
  the A0 amendment (`docs/roadmaps/LOOM_DECISIONS_2026-11-03.md:59-67`).
- `lower_to_lir` is unchanged, so production still stops at `UsageLinearityAuditUnavailable`.

### 2.5 Tests (all pass, run here)

1. Classes round-trip to the specification's table.
2. Lattice laws (exhaustive over the four classes): order, meet as greatest lower bound, join as least upper bound, Affine ∥ Relevant.
3. Use ranges demand exactly the missing capability.
4. Builtins, products, sums, empty product and callables derive as specified.
5. Missing protocol, empty coproduct and unknown object fail closed.
6. Recursive spaces take the greatest fixed point.
7. Structure shapes get the same rules; machine-only scalars (F64) fail closed.
8. Integer programs may copy and drop freely.
9. A closure over integers passes through a higher-order `apply`.
10. **Refusal, duplication:** `fn{dup,{f},{f,f}}` → `DuplicatedWithoutAuthority` (Linear, range {many, many}).
11. **Refusal, discard:** `fn{ignore,{f},0}` → `DiscardedWithoutAuthority` (Linear, range {0, 0}).
12. **Refusal, moved borrowed capture:** moving a captured callable out of a reusable closure → `BorrowedValueConsumed`.

## 3. Measurement (run here)

### 3.1 The census

The census test is `census_of_repository_fixtures` (ignored by default). It ran every `.loom` file under:
- `tests/fixtures`;
- `tools/tests/semantic_boundary`;
- `src/compiler/categorical_elaboration/fixtures`;
- `src/pcg/phases/binding/fixtures`;
- `src/compiler/backend_regression/fixtures`;
- `src/compiler/g080_f02_tests`.

The pipeline was link → EffectAuditPipeline → audit. The whole census takes about 47 s. Its per-file output is in
`cloud-reports/USAGE_LATTICE_CENSUS.tsv`.

| Outcome | Fixtures |
|---|---|
| Accepted | 36 |
| Refused by the usage audit | 9 |
| Stop before the audit: semantic derivation or effect resolution fails (unground polymorphic outputs such as `lambda_01_id`; Iterate capture prefix in `captured_tail_recursion`) | 18 |
| Do not link (private P0 operations unavailable on the production route; deliberately malformed binding fixtures) | 12 |

### 3.2 The 9 refusals

| Fixture | Refusal | Reading |
|---|---|---|
| `demo/03_shared_closure_graph`, `lir/wrap_shared`, `lir/wrap_shared_twice` | borrowed-value-consumed: captured `f` passed by value (`wrap_consume{f}`) from inside a curried helper | **Genuine under today's record.** The partial closure is `Multiple`/`Borrowed`, so moving its captured, non-duplicable `f` out would duplicate it across calls. `wrap_consume` (single use) is accepted. |
| `returned_callable/TOP` | a callable parameter `k` only invoked and never consumed, so it is dropped; loop-carried callables dropped on exit | **Genuine under today's record** (no Discardable guarantee), and partly the loop rule's conservatism |
| `returned_callable/A`, `B`, `VARIABLE`, `LET` | as TOP, plus duplication and use after consume of a callable parameter used in two branches and re-passed | Mostly genuine under the record; partly the let gap below |
| `returned_callable/SCALAR` | `let{run, fn{loop…}, run{2}}`: the let-bound closure `run` is a parameter of the generated let helper; it is invoked but not consumed, so it is dropped | **Prototype gap.** DB-12 says a let binding is a custody move, not a callable interface (`LOOM_UL_DESIGN_DECISIONS_2026-10-04.md:101`). The prototype does not implement that, so the closure's intrinsic Unrestricted class is lost. |

INFERENCE: with today's uniform record, no closure-carrying program that drops or shares a callable can pass. Any real UL needs the CM→UL
checkpoint first.

### 3.3 Nothing weakened elsewhere

- The change only adds a module, two read-only accessors and new pipeline types. `lower_to_lir` and its source-scan guards are untouched.
- The full library suite (4,664 tests) was **not completed**. It is too slow for this session, and I stopped it twice.
  - About 250 tests ran.
  - One failed: `backend_regression::cap_attrib::diagnostic_meter_shapes_fit_all_families_without_armed_storage_growth`. It passes when
    run alone (`1 passed`). It reads and writes process-wide static counters, so INFERENCE: it is sensitive to running in parallel and
    unrelated to this change.
- NOT RUN: the complete suite, `--all-features`, and the integration tests in `tests/`.

## 4. What the specification leaves open, and what the prototype chose

Every choice in this section is PROPOSED, and each is named in the code.

1. **The meaning of `required_*`.**
   - ULA:546-551 says these flags must be given guarantee semantics; I read them as exposed guarantees.
   - Today they are all false, so every callable is Linear.
   - What a protocol should guarantee for, for example, closures over integers is the open CM→UL checkpoint (ULA:114-131).
2. **Parameter modes.**
   - No semantic authority for Borrowed/Consumed exists yet (ULA:65-87).
   - The prototype infers modes from bodies only for definitions that are called directly and never escape. Closures, exported and
     first-class definitions own their parameters.
   - Since every top-level function with parameters becomes curried closures (`src/compiler/monomorphization.rs:121-128`), almost
     everything is in the second group.
3. **Generated curry and let helpers.**
   - They carry the same `Multiple`/`Borrowed` protocol as user closures.
   - DC-9 (one-shot generated Curry/Eval) and DB-12 (let as custody) are selected on paper (`LOOM_UL_DESIGN_DECISIONS_2026-10-04.md:46,
     101`), but nothing marks a helper as generated. This alone decides most of the refusals in section 3.2.
4. **Declared usage ceilings** (ADR 006) are still `ResearchOnly`/Open (`docs/adr/006-declared-usage-restriction.md:3`). So today the
   only non-Unrestricted values in the language are callables. Without them, no scalar program can ever be refused.
5. **Recursive value spaces.**
   - The target says greatest fixed point; the contract defers the solver.
   - The compiler produces no recursive semantic objects today (`src/compiler/semantic_signature.rs:3200-3202`).
   - The prototype implements the fixed point and tests it only on hand-built tables.
6. **Evaluation order inside Fanout.** It decides use-after-consume. The prototype assumes left then right.
7. **Iterate.** The contract requires a complete `LoopBackedgeUsagePlan`, which is unspecified in code. The prototype's per-iteration
   rule is conservative.

## 5. What a real implementation needs beyond this prototype

1. **The CM→UL interface checkpoint:**
   - per-protocol guarantees;
   - semantic parameter and result modes;
   - one-shot generated helpers (DC-9);
   - let custody (DB-12).

   Without these, a real audit refuses the closure fixtures above.
2. **Semantic value spaces for every node.**
   - Closure-body nodes have no semantic signature (`src/compiler/semantic_signature.rs:3005-3015`).
   - **Prototype shortcut (PROPOSED):** the prototype reads shapes from the structure table (`ConcreteMorphismSignature`, a LIR type),
     taking capabilities only from semantic rules and refusing physical-only scalars and carriers. A real pass must not lean on physical
     shapes (TS:1886).
3. **Precise captures.**
   - Map the topology's `ordered_logical_captures` (`src/pcg/callable_topology.rs:55-69`) to values.
   - The prototype moves the whole elaborated context into each closure. The environment class is the meet over construction sites.
4. **The rest of ULA:**
   - obligation lineage identities and immutable records (TS:1060+);
   - borrow roots, promotion and escape;
   - the atomic call-entry transaction;
   - complete loop backedge plans;
   - recoverable-failure paths;
   - dictionary escape;
   - resource budgets;
   - an independent reconstruction check;
   - canonical, fingerprinted summaries, so that calls find callee summaries by fingerprint (R4, R1);
   - most of the 40 rejections in ULA:920-972.
5. **Sealing.**
   - A pass-private consuming capability instead of a read-only accessor plus a borrowing report.
   - Then the production `lower_to_lir` transition, with its source-scan guards updated, once the owner authorizes the cutover.

## 6. Hand-off and continuation

- **State.**
  - The branch is pushed. The working tree is clean at `01581ba`, plus this report and the census TSV.
  - Rebuild the tests with `cargo test --locked --lib --no-run` (about 4 min here).
  - Run them with `cargo test --locked --lib usage_lattice`.
  - Run the census with `cargo test --locked --lib census_of_repository_fixtures -- --ignored --nocapture`.
- **Interrupted, not committed: a counterfactual policy.** "Every protocol guarantees Unrestricted, and every construction must satisfy
  it." It would size the CM→UL gap exactly: how many of the 9 refusals disappear. I reverted it to keep the tree consistent.
  Re-implementing it means:
  - add a `ProtocolGuaranteePolicy` parameter to `audit_module`;
  - apply it in `ProtocolUsageFacts` lookups;
  - add a census column.
- **Also not done:**
  - DB-12 let custody: the helper parameter's class would be the meet of the arguments at its immediate-application sites;
  - precise-capture mapping;
  - the complete full-suite run.
- **For the owner:**
  - whether a protocol may guarantee Discardable or Duplicable when all its admitted constructions are Unrestricted;
  - whether generated curry and let helpers get one-shot protocols.

  These two decisions, more than any code, determine how much of today's closure-using code a real UsageLinearityAudit can accept.

## 7. Addendum: the counterfactual protocol guarantee (commit after `7c529b2`)

**One correction,** now applied throughout: the census covers **75** fixtures, not 76. The earlier count included the test-summary
line, and there was no fixture that hit an exception. So 45 reach the audit: 36 accepted and 9 refused; 30 stop earlier.

### 7.1 What was added

SOURCE:
- `audit_module` now takes a `ProtocolGuaranteePolicy`, applied in every `ProtocolUsageFacts` lookup. The lookups cover value-space
  derivation, the closure guarantee for unidentified callables, and each call and construction site.
- **`RequiredFlags` is the default and today's behaviour.** `usage_report` and `audit_usage` use it.
- **`CounterfactualUnrestricted` is a measurement only, never an adopted rule:**
  - every protocol guarantees Unrestricted;
  - every construction must still satisfy that, or the audit refuses with `ProtocolGuaranteeNotSatisfied`.
- `usage_report_with_policy` exposes it. The census prints one more column for it.

### 7.2 Results (run here)

**Tests.** `cargo test --locked --lib usage_lattice`: **13 passed, 0 failed, 2 ignored** (the census and a debug dump). That is the 12
earlier tests, unchanged, plus one new test: the policy is opt-in, the default refuses a dropped closure, and the counterfactual admits it.

**Census** (`cloud-reports/USAGE_LATTICE_CENSUS_COUNTERFACTUAL.tsv`):
- **Default policy:** unchanged, 36 accepted and 9 refused.
- **Counterfactual:** **all 9 refusals disappear.**
- **No accepted fixture changes,** and no construction violates the stronger guarantee: zero `ProtocolGuaranteeNotSatisfied`. Every
  closure in this corpus captures only integers or closures that are themselves Unrestricted, so the counterfactual guarantee is
  satisfiable here. It would not be once a closure captures a genuinely restricted value; today no such value exists (ADR 006 is open).

### 7.3 Each refusal, and which open question it depends on

The two open owner questions:
- **Q1:** may protocols guarantee Discardable or Duplicable?
- **Q2:** do generated curry and let helpers get one-shot protocols?

The counterfactual answers only Q1, with both guarantees granted. The Q2 column below is INFERENCE from each refusal's kind and the
source; I did not measure it.

| Fixture | Default refusal | Disappears because | Q1 needed | Q2 alone enough? |
|---|---|---|---|---|
| `demo/03_shared_closure_graph` | captured `f` moved out twice (`wrap_consume{f}` ×2) | `f` becomes Duplicable | Duplicable | No: two moves of one value need Duplicable even if the helper's environment is consumed once |
| `lir/wrap_shared` | captured `f` moved (`wrap_consume{f}`), then invoked (`f{y}`) | as above | Duplicable | No: an invoke after a move is use after consume without Duplicable |
| `lir/wrap_shared_twice` | captured `f` moved twice | as above | Duplicable | No |
| `returned_callable/TOP` | callable parameter `k` invoked but never consumed, so dropped; loop-carried callables dropped | callables become Discardable | Discardable | No: the drop is of a parameter, not of a helper environment |
| `returned_callable/SCALAR` | let-bound closure `run` invoked, never consumed, so dropped | `run` becomes Discardable | Discardable, **or** DB-12 let custody (not one of the two questions) | No: a one-shot helper concerns its environment, not its parameter |
| `returned_callable/A`, `B`, `VARIABLE` | callables dropped, plus one duplication and one use after consume of a callable parameter | callables become Unrestricted | Discardable and Duplicable | No |
| `returned_callable/LET` | as A, with two duplications | as above | Discardable and Duplicable | No |

**Reading** (INFERENCE):
- All 9 refusals depend on Q1. Six need a Discardable guarantee and seven need Duplicable.
- Q2 alone would remove none of them: each refusal is a second move, a move followed by an invoke, or a drop of a parameter or a
  let-bound value, never only a re-capture into a reusable helper.
- Q2 still matters for soundness once Q1 is answered narrowly, for example "Duplicable only when every admitted construction is". If any
  closure captured a restricted value, its curried helpers would need one-shot protocols to pass it along.
- Not measured: a Q2-only policy, DB-12, precise capture, and the full suite.

## 8. Review K72 repairs

An independent review checked the prototype as it stood before the counterfactual. It confirmed the four-class algebra, meet and join,
and asked for the repairs below. All code is in `src/compiler/usage_lattice.rs`; the controls are in
`src/compiler/usage_lattice/tests.rs` (tests named `k72_*`).

### 8.1 The fixes and their controls

**K72-F01 (high): branch arms checked each other's atoms.**
- **The defect.** Every arm was evaluated before the join, and the first arm's ledger was grown to the final atom count. So the first
  arm's check retired later arms' atoms at zero uses, and the later arm then skipped them.
- **Its effects.**
  - A later-arm illegal copy was missed. The witness is the reviewer's: a static function in the first arm, a borrowed Linear callable
    view in the second.
  - Spurious discards were reported, because later-arm atoms were seen at zero uses (INFERENCE from the census, 8.2).
- **The fix.** Each arm records its exclusive allocation range `[start, end)` when its evaluation finishes (`ArmResult`). It checks and
  retires exactly that range with its own ledger. `check_atoms` now takes a range. The `Iterate` per-iteration check uses its exact
  range too.
- **Controls:**
  - `k72_f01_a_later_arm_borrowed_copy_is_refused_in_both_arm_orders`. This is the reviewer's `fallback`/`choose` program in both arm
    orders. Both refuse with `BorrowedValueConsumed` (a Linear capture), and the counterfactual accepts both.
  - `k72_f01_nested_joins_check_each_arm_range_exactly`: the borrowed copy nested in an inner join, in a later and in an earlier arm.
  - `k72_f01_affine_duplication_across_a_join_is_refused_but_its_drop_is_not`. Under the control policy `CounterfactualClass(Affine)`,
    an owned parameter consumed twice in one arm and never in the other gets range {0, many}. That refuses duplication only.
  - `k72_f01_an_owned_linear_value_consumed_once_per_arm_is_accepted`: the owned-Linear positive.
  - **Witness check (run here):** with the old range temporarily restored, both later-arm controls **fail**. With the fix, all four
    pass.

**K72-F02 (medium): the structure solver could oscillate.**
- **The defect.** A cycle through three unsupported scalars made the first-error witnesses alternate, so `changed` never cleared.
- **The fix.** `derive_structure_capabilities` now runs three bounded, monotone phases:
  1. own leaf refusals;
  2. an absorbing "unsupported" least fixed point, at most `n + 1` sweeps;
  3. the capability greatest fixed point over supported shapes only.

  The diagnostic is chosen separately: the first own refusal reached breadth-first in child order.
- **Control:** `k72_f02_a_cycle_through_three_unsupported_scalars_terminates_and_refuses`. It uses the reviewer's A→B→C→A cycle with
  F32/F64/I8 leaves. Each node refuses with a fixed diagnostic and the sweep count is bounded. The same cycle with supported leaves
  gives Affine.

**K72-F04 (medium): empty products became Unit without evidence.**
- **The defect.** A raw empty product became Unit and Unrestricted without the constructor's Unit-equivalence evidence (ULA:219-224,
  DC-7).
- **The fix.** `derive_value_space_capabilities` takes a `UnitEquivalenceEvidence`, which binds each object id to the exact object it
  was issued for:
  - a missing record refuses with `EmptyProductWithoutUnitEvidence`;
  - a record whose object changed, or which was issued for a non-empty object, refuses with `UnitEvidenceMismatch`.

  No producer exists in the compiler, so `audit_module` passes none, and raw empty products are refused in this profile.
- **Control:** `k72_f04_empty_products_need_matching_unit_evidence` covers present, missing and two kinds of changed evidence.

**Notes.**
- `UsageClass` and `UsageCapability` no longer derive `Ord`/`PartialOrd`. `PartialOrd` is now the semantic partial order, which gives
  `None` for Affine against Relevant. `UsageClass::serialization_index` is the named listing order.
- **Control:** `the_class_order_is_the_semantic_partial_order`.

### 8.2 Reruns (run here)

**Tests.** `cargo test --locked --lib usage_lattice`: **20 passed, 0 failed, 2 ignored** (the census and a debug dump). That is the 13
earlier tests plus 7 new.

**Census** (`cloud-reports/USAGE_LATTICE_CENSUS_COUNTERFACTUAL.tsv`, regenerated):
- 75 fixtures; 45 reach the audit.
- **Default policy:** 36 accepted, 9 refused.
- **Counterfactual:** all 45 accepted.
- Every fixture's accepted or refused outcome is unchanged under both policies, and the refusal kinds are unchanged.
- The discard-refusal counts fell by 3 in each of `returned_callable/A`, `B`, `LET`, `TOP` and `VARIABLE`. INFERENCE: these were the
  spurious later-arm discards from F01.
- No raw empty semantic product occurs in the fixtures, so F04 refuses none of them.

### 8.3 The spike's global flag

The review notes that the spike's usage audit treats every callable as Unrestricted through a global flag (`semantic_signature.rs:3185`
on the spike; `usage_linearity_spike.rs:274-300`).

On `cloud/lattice-native-route-1` (commit `422a2f9`) **the route does not depend on it** (SOURCE, checked there):
- `CompilerPipeline::audit_usage` calls the lattice audit (`usage_report_with_policy`).
- The only reader of `usage_spike_unrestricted_nodes` and `callables_capture_only_unrestricted` is `usage_linearity_spike::audit`, which
  nothing calls any more.
- The spike's table is still computed in `semantic_signature.rs` and carried in `MonoCatModule`, but nothing on the route reads it.
  Removing it was not done.

Per the instruction to commit only to this branch, `LATTICE_NATIVE_ROUTE.md` on that branch is not updated; this section records the
answer.
