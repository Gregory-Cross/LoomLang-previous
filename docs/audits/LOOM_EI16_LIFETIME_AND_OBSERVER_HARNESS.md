# EI16: earlier input release and observer harness

Bounded implementation and diagnostic checkpoint; no independent acceptance,
initializer successor admission, changed ceiling, production V5/UL or Git
publication. The [live roadmap](../roadmaps/LOOM_NEAR_TERM_EXECUTION_STATUS.md)
retains those separate boundaries. External evidence is under the existing
September 9 visualization workspace's `ei16/` directory.

## Implemented and checked

P now drops its six-field completed source-input bundle after successful D and
the existing predecessor census/peak observation, before the separate frozen-source
revalidation. No later consumer borrows those inputs. Both independent
reconstructions remain; charges, reservation expressions and ceilings are unchanged.
A final-field test-only Weak sentinel reports actual preceding field destruction,
not a nearby source marker or allocator bytes. Tests exercise success on chain
and cycle, and a late rejection after reconstruction, preserving source, original
nonempty V4 topology, terminal counters and released observer/meter ownership.

The negative control moved only `drop(inputs)` back after validation. It compiled;
both exact lifetime tests failed at the intended revalidation-entry assertion:
zero completed input drops instead of one. Root restored the exact positive
postimage in a guarded finally block. This is a discriminating lifetime regression,
not a universal allocation theorem. The retained positive and negative executables
are distinct; a cached mutant executable is never evidence of the restored source.

The default edit profile passed 94 unique library tests, with one manual probe
ignored. Formatting, `cargo check --tests`, build, nonzero enumeration and scoped
whitespace checks passed. The first format check failed on three formatting-only
hunks; that output is preserved, and the formatted rerun passed. Existing compiler
warnings remain in the raw logs. Full default/all-feature submission matrices are
owner-deferred, not waived. No tests were removed.

A fresh execution of the source-matched retained baseline and the newly built
positive each ran the same two-owner capacity case. All 1046 diagnostic lines
matched exactly, including counters and modeled peak. This does not measure local
heap coexistence, total allocation or whole-invocation heap peak; profiling remains
separate and must start before input construction.

## Observer harness: native evidence, not Kani proof

The private child
[`observer_harness.rs`](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/authority_observation/observer_harness.rs)
calls the actual observer through one real Vec-owning `CloneProbe` and a scripted
callback. Seven native tests share predicates with five proposed Kani entry points.
Clone payload lengths are 0–2 and byte counts equal actual payload lengths; distinct
charge/add harnesses retain full-width usize operands and error payloads.

Predicates check exact authorization/Clone order and content, retained earlier
effects, first-error precedence, zero-charge failure latching, shared handles,
independent observers and the deliberately nonterminal arithmetic/unequal-length
fast paths. Disabled-observer behavior stays explicit. The trace's finite capacity
is asserted, not assumed. Unwind 16 and reachability covers are proposed, not
demonstrated complete for Kani's dependency translation.

Native builds use `cfg(test)`, not `cfg(kani)`. Cargo's new check-cfg registration
recognizes the name without enabling it. First symbolic execution proposes
`cfg(kani)` without `--tests`; real Rc/RefCell/callback, library and Linux support
remain unestablished. The owner selected WSL2/Ubuntu setup, but installation is
not a proof. Exact setup disposition is retained in the final EI16 receipt.

This is level 1 helper sequencing with a concrete witness, not universal Clone
behavior, P adapter/meter/census composition (level 2), or a production size-producing
caller's byte sufficiency (level 3). Future P checking must separate coherent
census<=meter states from deliberately incoherent defensive partial-update tests.
The [verification plan](../tooling/LOOM_COMPILER_VERIFICATION_PLAN.md) incorporates
the supplied review's configuration, nextest isolation/retry and profiling rules.

## Count findings and remaining compiler work

Two new actual-constructor tests pass. The existing private initializer fixture
retains H=8/B_req=6/lookup=10 versus the old draft's 5/3/8. The ProductSpread fixture
owns equal-content but distinct application/census arrays, each containing three
values. Under symmetric value-record units, its whole bundle owns 20 while P's
present census counts 17 and the old candidate bound was 19. These are source and
representation findings, not an executed capacity-limit breach or byte defect.

The [corrected bound account](LOOM_INITIALIZER_PRECONSTRUCTION_BOUND_2026-09-12.md)
separates exact counts, conservative candidate envelopes, current private entries
and the future distinct initializer successor. P's record census is **not repaired**
in this increment. A narrow source-bound disposition must choose symmetric census
coverage or a reviewed representation change. Full V4/original-topology and nested
live-owner coverage remains open; the earlier P drop does not remove D's internal
assembly/replay peaks.

The original EI14 bound delivery contained the erroneous equations. Root's bounded
assignment/postimage check attributes those documentary omissions to that subagent
delivery, not to the later fix or the separately assigned origin/meet reviewer.
The linked append-only assessment correction preserves the original grades and
reduces affected correctness/coverage from 4 to 3. This does not attribute authorship
of the pre-existing P census to that equation-writing subagent.

## Pinned Verus applicability triage

The bounded source/receipt triage in `ei16/toolchain-triage.md` distinguishes three
roles. Release workflow and embedded metadata indicate a 1.98.0 verifier build,
but no archive-to-build attestation was supplied. The launcher configures the
separate 1.98.0 frontend; historical loaded DLL identity was not captured. The
extracted append receipts are verification-only library runs without `--compile`,
not native append executable validation.

The explicit append source lacks the boxed-async Service form implicated by
[Rust issue161441](https://github.com/rust-lang/rust/issues/161441). That does not
clear the verifier, macro/library or dependency stack; ordinary dynamic dispatch
alone also does not establish exposure. Keep old pins/results qualified, without
blanket invalidation or an automatic Rust substitution. Before expanded reliance,
obtain the missing provenance/applicability evidence or select and separately
validate a supported corrected bundle. Unrelated V4 EA work need not wait.

The unsupported parser experiment is parked until a supported release or separately
reviewed executable adaptation addresses its nested-static limitation. No additional
parser proof or mutant execution is claimed.

## Exact receipt routes

- `checks-r2/summary.json`: positive source inventory, executable, command/output
  identities, 94 passes and one ignore; `matched-capacity.json` binds comparison.
- `drop-negative/result.json`: compiled mutant subject and both intended failures;
  final preservation receipt verifies the restored positive source.
- `bound-review.md`: original author's fresh count audit, not independent acceptance.
- `lifetime/REPORT.md`, `kani/README.md`, `kani/MUTATIONS.md`: immutable worker
  deliveries; mutation proposals are not all executed controls.
- `FINAL_VERIFICATION.json`: final source/postimage, documentary and preservation
  checks, setup disposition and remaining omissions. No review ZIP is implied.
