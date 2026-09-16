# Verus next targets and proof-infrastructure follow-through

## Reviewed state and boundaries

Both supplied follow-through reviews (`dd3f00f9-8832-4751-ac4c-98458926deae`,
`8957295f-f482-4acf-bbbc-4d31bc7cf398`) accept the bounded early initializer entry
and three additive observer regressions in the exact early-entry/proof/bound ZIP,
SHA256 `822ffd9f65dfff179ab472d4309deb6088eed3283fbab10c121fda791f8fbae2`.
Its 748-file inventory is `b4b248aed1f9b1d7761d3ae7f0faceea599b315cb995d8ddf8ff43e576ad4f61`.
Neither review ran Rust or Verus. They checked the supplied source, patch/manifest
bindings and logs; their Python discriminators concern reusable infrastructure.
Acceptance is not extended to subsequent edits or full initializer admission.
The later verification review refines the next work order below; its incorporation
reports no new proof, test, installation, profiling or completed applicability
triage. Pinned source/receipt claims in this account remain historical, not claims
that subsequent live-source edits have the same identity.
See the subsequent [EI16 audit](LOOM_EI16_LIFETIME_AND_OBSERVER_HARNESS.md) for
the actual lifetime/harness increment and bounded three-role toolchain triage.

The original normal-Python proof runs selected the intended distinct subjects and
remain valid at their stated extracted-copy scope. Historical runner/checker
scripts are preserved, but their assertions, selected-target snapshot exclusion
and incomplete receipt-roster binding are not suitable repeatable acceptance
checks. The bounded correction replaces those predicates with explicit failures,
binds the actual selected source before/after execution, and ties each required
positive/mutant role to its exact subject, options and function-level result.

The replacement is external `ei15/tooling/proof_runner.py` plus `proof_tools.py`;
old scripts/runs are immutable history. In the recorded EI15 verification,
nineteen Python tests passed in each of normal, `-O`, and `-OO` modes, including
authentic historical roster acceptance
and the reported negative controls. Root repeated all 57 executions and ran a
fresh append positive plus the three distinct mutants through the new runner;
the exact roster/function/diagnostic classifier passed. This rerun adds runner
assurance, not new compiler-function coverage. Root receipt:
`ei15/root-verification/result.json`, SHA256
`7dae9ba2dc35187eecea78c56a92b8c8a4479c8972fbc48e7fe0fb5596590acc`.
Runner SHA256 `572bd1c1ea5818dbcbc2a34af46bc80e21194d7855bbdc9b6a042966bf27ac2b`;
acceptance module `fbe4970823fdbf19cf629899b30bbb66cd904d38decbbfbd9acc39a8dde81e71`.
The fixed classifier covers the named append roster; a different proof needs
its own expected subjects and obligations. It is not signed attestation or a
complete dependency-closure checker.

## Selection policy

Prioritize a useful independently stated invariant, exact production-code
correspondence, stable dependencies, consequential failure modes and manageable
maintenance. Do not choose by pipeline order or raw verified-function count.
Frontend work belongs early, but does not need to finish before other compiler
boundaries can be verified. Keep the verification track optional alongside
Foundation development, not a new release prerequisite.

Loom's production parser constructs `SurfaceGraph` directly. A lexer/cursor proof
does not introduce an AST, prove grammar agreement, or establish graph/semantic
correctness. A broader parser theorem must connect source/token grammar to the
complete graph, including source order, spans, delimiters and recovery outcomes.
Safe indexing and progress are valuable narrower obligations, not synonyms for
that theorem.

[CakeML's frontend account](https://cakeml.org/index.html) distinguishes parser
correctness against declarative syntax from backend behavior preservation.
[Verified parser research](https://cambium.inria.fr/blog/verifying-a-parser-for-a-c-compiler/)
likewise connects returned semantic values to a grammar. These are precedents,
not proof of Loom or a recommendation to replace its representation.
[Verus's string guide](https://verus-lang.github.io/verus/guide/strings.html)
describes character-sequence views; actual pinned library support still governs
whether Loom's iterator/UTF-8 operations can be verified without new trusted code.

The six-target investigation (`ei15/targets.md`) recorded this candidate order
as a working engineering recommendation, not a newly adopted specification or
gate. Its parser candidate is now parked at the support boundary described below,
not an active prerequisite for the observer pilot:

1. Parser `current`, `is_at_end`, `advance`, `skip_to_recovery_point`: exact token
   selection/EOF, safe advancement and first synchronization/closer behavior.
2. Semantic-object comparison and initializer checking, beginning with exact
   lookup/graph/library dependency closure and the already accepted contract.
3. Lexer cursor/trivia/UTF-8 boundary handling, after specifying the actual
   CharIndices/Peekable dependencies missing from the pinned library search.
4. Parser frame scheduling and complete SurfaceGraph construction against an
   independent grammar/graph relation.
5. Canonical index section consumption/framing and its actual metered callers.
6. Reservation arithmetic only after actual collection and live-owner bounds
   are established; do not prove the old coefficient simply because it is easy.

The first parser draft preserves all four routine bodies, every Token variant
and Parser field, including the file path and nested default-EOF static. Its
contract admits arbitrary usize positions without assuming a final EOF sentinel.
It deliberately permits no movement at a synchronization token. Thus even a
successful proof would not by itself establish progress of the entire parser.
Exact extraction/correspondence is checked separately from verification results.

The real positive did **not** verify. Attempt 1 exposed two proof-annotation
type errors; the preserved R2 changes only Seq-index notation and mathematical
integer casts (plus the trailing blank line). R2 then failed before theorem
checking because pinned Verus rejects the unchanged function-local `DEFAULT_EOF`
static as an unsupported internal item statement. No parser functions were
proved and neither mutant was run. This is a tool-support boundary, not a
counterexample to parser correctness. PathBuf support remains unestablished.
Root checked the exact R2 delta against the already checked original copy:
`ei15/parser-r2-correspondence.json`, SHA256
`5780f8b55977c9a48dbe7afa46c76a56072cff9dabc9841af536a9895889d86b`.
Actual run receipt SHA256
`565afca9363780c51627818e5e474b2d2763413959c2e6b47a3a651986f41783`.

The parser target is **parked** until a supported verifier release handles the
nested static or a separately reviewed executable adaptation addresses it. No
further annotation churn is selected while that support failure is unchanged.
Do not silently hoist or replace the static, introduce a trusted body, or call
an adapted implementation the same exact-copy proof. A resumed frontend proof
must explicitly account for any adaptation and retain the independently stated
contract and negative controls; PathBuf/library closure must also be established.
The broader [verification plan](../tooling/LOOM_COMPILER_VERIFICATION_PLAN.md)
selects a small actual-Rust Kani boundary pilot next, without a frontend-first
requirement. No Kani run or new tool installation is claimed.

### Next observer pilot: separate evidence levels

Start with the actual generic `clone_source_canonical<T: Clone>` helper,
instantiated with the stated Clone witness and custom sink, then bind the real P
adapter, meter and census. These establish, respectively, bounded authorization/
failure sequencing and accounting composition for the selected inputs. Neither
proves that a real caller's supplied byte count covers its cloned owned buffers;
that requires a third, actual size-producing caller subject. Charging one byte
for a seven-byte clone can obey the helper's sequencing contract while exposing
a caller-count defect. Do not replace the caller with an idealized API or claim
a concrete Clone witness proves every `T: Clone`.

Bind `cfg(kani)`, host-side `cfg(kani_host)`, `--tests`/`cfg(test)`, development
dependencies, concrete Clone implementation, selected observer hooks and P's
test-only Drop/counter behavior, and custom-versus-real callbacks. Prefer a
crate-local verification module using existing private functions without
widening production visibility. Separate a normal coherent meter/census harness
(initialization and preservation of category/aggregate census <= meter with
aligned charges) from deliberately incoherent defensive fault injection. Meter
success rules out corresponding census overflow under that invariant; prove the
invariant rather than demanding an unreachable production cover. Defensive
coverage still checks meter-first/category-before-aggregate updates, no rollback
and latching. Include zero-amount charge after failure, successful zero-byte
Clone entry, shared failure across handles and isolation of an independent
observer. These are proposed controls, not completed proofs; the plan supplies
the bounded roster and stop conditions.

### Tool-bundle applicability remains a separate check

The R2 log identifies the verifier bundle's Rust as 1.98.0. This is separate from
Loom's production compiler toolchain. Rust's
[1.98.1 release notes](https://doc.rust-lang.org/releases.html) report a 1.98.0
vtable-generation miscompilation. Before expanded reliance, distinguish the
compiler that built the verifier executable, the compiler/frontend bundled with
the verifier for translation/checking, and the compiler used for any extracted
executable's native check. Inspect the actual trait/async configuration implicated
by the [reported issue](https://github.com/rust-lang/rust/issues/161441); a version
string or dynamic dispatch alone establishes neither exposure nor its absence.
Assess a supported corrected bundle as a new identified verification subject,
not a silent compiler substitution beneath pinned Verus. No completed triage,
affected proof, automatic production upgrade or retrospective invalidation is
claimed. Unrelated V4EA work on production Rust 1.96.1 can continue.

## Initializer development remains separate

The source-to-collection, simultaneous-live-owner and checked-arithmetic
obligations remain distinct. The earlier narrow Q review did not close all H/W/
index terms or the initializer delta. A fourth owner invalidates a three-generation
explanation, not necessarily the old numerical ceiling. No capacity violation is
claimed merely from that observation.

At the pinned EI15 baseline, the first proposed lifetime candidate was moving
P's existing `drop(inputs)` to after successful D derivation and before the
separate frozen-source validation, after confirming all remaining uses. That
proposal targets later overlap, not the earlier D derivation's peak or work
already charged; this historical description is not a claim about subsequent
implementation or measured results. The assembly-to-core move is a separate
copy-removal candidate. Preserve independent expected reconstruction; do not
reuse stored answers to create the supposedly independent expectation.

Distinguish a demonstrated removal of local coexistence from a change in whole-
invocation peak/total allocation. For a selected profiling experiment, start
before input-bundle construction, checkpoint before/after the proposed release,
continue through reconstruction and after dropping returned authority, and compare
matched baseline/candidate process boundaries and allocators. Authority still live
at successful return is not thereby leaked. Choose the smallest contract-preserving
change that removes a demonstrated unnecessary owner, not one selected merely for
apparent simplicity. Heap measurements do not establish the universal logical
record bound. No measurement is reported by this review incorporation.

If nextest is selected for the focused suite, its process-per-test model must not
stand in for a same-process repeated-use test: compile/prepare, drop returned
authority, and compile/prepare again within one test. Serial nextest still differs
from a normal cargo-test binary. Disable automatic retries for the pilot, preserve
every attempt and the first failure, and retain the mandatory owning test command.
This is an additional experiment, not a replacement or an existing-bug claim.

The complete account must classify both retained original V4 topology (required
for restoration) and the rebuilt module topology; source census S does not silently
cover their contained records. The borrowed initializer accessor also traverses
semantic structures and allocates pending/active/completed collections. Include
that work in future observing-consumer preflight, preserving resource interruption
as distinct from absence or semantic invalidity. No cache or validation omission
is selected here.

For copy removal, preserve semantic authority and its canonical content; reconcile
changed charges and accounting-bearing readiness bytes separately. Removing real
work can change resource rejection or expose a later error; do not retain phantom
charges or demand every historical accounting byte/error remain identical.
Validate actual coexistence boundaries with independently enumerated collections
and a late rejection before claiming the chosen allowance is sufficient.

Full initializer admission, quota changes, production V5/UL, toolchain changes,
test deletion and prior CM/R1/Closure reopening remain outside this increment.
No full compiler matrices are required for the external Python/proof-only repair;
mandatory later submission matrices are not waived.
