# Compiler verification portfolio: bounded implementation questions

Planning update, 2026-09-12. The owner requested this documentation and roadmap
increment; it installs no tools and reports no new Kani, Miri, profiling,
extraction, mutation or security-audit execution. The [living implementation
roadmap](../roadmaps/LOOM_NEAR_TERM_EXECUTION_STATUS.md) remains the sole queue.
This plan supplies methods and exit evidence, not new compiler gates or blanket
permission to execute every pilot. W1-FND remains the development priority.
The subsequent review incorporation refines the proposed claim boundaries only;
it reports no additional execution, installation or completed applicability triage.
Subsequent implementation and native-check outcomes are recorded separately in
the [EI16 audit](../audits/LOOM_EI16_LIFETIME_AND_OBSERVER_HARNESS.md); they are not
a Kani proof or toolchain clearance. The subsequent
[EI17 audit](../audits/LOOM_EI17_ADAPTER_CENSUS_AND_VERIFICATION.md) records actual
WSL2/Ubuntu/Kani installation, the full-crate MSRV block and a separately labeled
extracted observer slice. That execution record supersedes setup-pending status,
not this plan's claim boundaries or the production toolchain.

## 1. Start with the next unanswered implementation question

**Next verification increment: the actual observer helper, then its accounting
adapter, under Kani.** The first question is whether authorization precedes the
protected operation through short success/failure sequences, not another isolated
reservation-arithmetic proof. Keep three separate evidence levels at the existing
observer/caller boundary in
[`authority_observation.rs`](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/authority_observation.rs)
and its real accounting connection in
[`i2p_private_candidate.rs`](../../src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology/i2p_private_candidate.rs).
The [existing observer audit](../audits/LOOM_VERUS_APPEND_AND_OBSERVER_2026-09-12.md)
supplies concrete regression behavior and explicit nonclaims. Start with
`AuthorityObservationV1::clone_source_canonical` (O:414–423), where a test value's
real `Clone` implementation can observe operation entry independently. Its
`i2pa_observer_source_clone_second_denial_retains_read_without_clone_or_retry`
regression (O:831) already demonstrates that observation pattern with a bounded
value and custom sink; it is not a Kani result or proof of P's adapter. Bind the
real `i2pa_authority_observer` adapter (P:550–569), category mapping, error mapping,
meter and independent census as the next dependency closure. Keep
`append_canonical_bytes` (O:442–452) as the byte-content companion once its
operation-entry observation is justified. Do not replace the difficult caller
with a newly invented idealized API.

| Level | Selected subject and claim boundary |
|---|---|
| Helper sequencing | Actual generic `clone_source_canonical<T: Clone>` instantiated with the stated Clone witness and custom sink: authorization, operation entry and failure sequencing within declared bounds, not a theorem for every `T: Clone`. |
| Accounting composition | The actual P adapter, category/error mapping, meter and census: their composition for the harness's stated inputs and initial states. |
| Caller byte sufficiency | One real size-producing caller: its supplied `canonical_bytes` covers the actual owned buffers cloned. The first two levels do not establish this relationship. |

For example, charging one byte for a seven-byte clone can satisfy the helper's
sequencing contract while the caller supplies an insufficient count. Do not add
an invented universal size check to the generic helper to hide that distinction.
Advance from the small Clone witness to the real adapter and then one actual
size-producing caller; report each result at its own level.

The [Verus charge](../audits/LOOM_VERUS_CHARGE_PILOT_2026-09-12.md) and
[append](../audits/LOOM_VERUS_APPEND_AND_OBSERVER_2026-09-12.md) results remain
exact extracted-copy theorems. The hardened
[proof infrastructure](../audits/LOOM_VERUS_PROOF_TARGETS_2026-09-12.md) preserves
source/receipt binding and distinct mutant roles; its fixed append classifier
does not automatically classify other subjects. Keep Verus for useful general
invariants, without requiring it to prove every earlier compiler phase first.

The attempted exact parser-cursor continuation is **parked at the pinned
verifier's unsupported nested `static DEFAULT_EOF`/internal-item statement**.
After annotation-only corrections, the positive still produced a VIR support
error: zero parser proofs; both proposed mutants remain unrun. This is neither
a counterexample nor an accepted proof. Retain the exact-source attempt and
diagnostics in external `ei15/execution-notes-r2.md`; the receipt is
`ei15/tooling/parser-runs/20260913T040216184898Z-25f46bc5/receipt.json`, SHA-256
`565afca9363780c51627818e5e474b2d2763413959c2e6b47a3a651986f41783`.
Do not move/replace the static or assume its behavior merely to obtain a green
run. Restart only when a supported verifier release handles the construct or a
separately reviewed executable adaptation supplies its preservation argument and
selected scope. Do not spend further annotation effort on the unchanged support
failure. PathBuf/library closure also remains unestablished. Loom constructs SurfaceGraph directly; no AST redesign, complete
grammar theorem or frontend-first prerequisite follows from this experiment.

## 2. Kani pilot: manner, acceptance and stops

Use an isolated, separately pinned Linux/WSL2 candidate environment; native
Windows is not a packaged Kani target in the current [installation
guide](https://model-checking.github.io/kani/install-guide.html). Setup feasibility,
tool acquisition, dependency identity and the exact execution command are the
first bounded work order, not an installation performed by this document.
Preserve the production MSVC toolchain and native regressions. Linux analysis
does not establish Windows-specific ABI/layout behavior.

Begin with at most two caller operations and tiny concrete structural capacities,
then name every size/sequence bound in the claim. Preserve the actual machine
width of counters, limits and numeric request parameters—no `u8` substitute for
`usize`/`u64`. Symbolic values may range over their full width while structures
remain small. Where the actual API derives a charge from slice length, retain
that relationship and report the bounded length domain; do not invent a large
slice or decouple charge from work to advertise wider coverage.

Bind the concrete verification configuration: `cfg(kani)`, host-side
`cfg(kani_host)`, whether `--tests` enables `cfg(test)` and development dependencies,
and every selected test-only branch. Record the concrete Clone instantiation and
custom-versus-real callbacks, including observer test hooks and P's test-only
Drop/counter behavior when selected. Prefer a crate-local verification module
using existing private functions; do not widen production visibility or expose raw
constructors just for the harness. [Kani usage](https://model-checking.github.io/kani/usage.html).

Keep [unwinding completeness
checks](https://model-checking.github.io/kani/tutorial-loop-unwinding.html).
Use [reachability/sanity
checks](https://model-checking.github.io/kani-verifier-blog/2023/01/30/reachability-and-sanity-checking-with-kani-cover.html)
for the positive and rejection branches admitted by each stated input domain.
Separate an unreachable branch under established coherent-state invariants from
an overconstrained harness; an unsatisfied cover is not automatically a production
defect. Deliberately insufficient unwind and overconstrained-assumption controls
must not receive a proof label. No assumption may pre-establish the relationship
under test. List substituted dependencies;
experimental [verified contracts/stubs](https://model-checking.github.io/kani/reference/experimental/contracts.html)
need separately established callee contracts and exact feature/tool bindings.

The required outcome roster is finite and independently stated:

| Case | Required observation |
|---|---|
| Both operations authorized | Exact reached operations, cumulative charges, retained prefix and final content |
| First succeeds, second meter reservation fails | First effect/accepted charge remains; second protected operation never starts; that rejected meter reservation leaves the meter unchanged |
| First authorization fails | Exact error and no protected entry; later calls obey the real observer's selected failure policy |
| Read accepted, write rejected within one caller | Read charge remains; destination unchanged and no protected append/Clone entry |
| Counter/aggregate overflow and distinct callback failures | Exact error precedence/payload and first-failure retention, not merely any panic/error |
| Coherent meter/census initial state and aligned charges | Establish initialization and preservation of the stated inequalities; cover only the reachable success/failure paths in this domain |
| Deliberately incoherent fault injection: meter succeeds, later census update fails | Preserve the actual earlier meter/census updates, latch the failure and forbid protected entry; label this defensive coverage, not a demonstrated normal production path |
| Zero charge after latched failure | No later callback; distinguish zero charged bytes from whether Clone is entered on an authorized zero-byte request |
| Shared versus independent observer handles | Shared handles retain the same first failure; a separate observer remains unaffected |

Observe protected-operation entry **inside that operation or through an
independently observable real callback**, not a second flag updated by the charge
helper. A Clone witness establishes Clone entry, not every Vec allocation or
temporary read. If the chosen append operation has no sound independent entry
observation, resolve that instrumentation/semantic boundary explicitly before
claiming no preauthorization work. Do not change production control flow to make
the property easier. The existing test-only `operation_boundary` callback is
not invoked inside these append/clone routines; naming it does not establish
coverage. A new append-entry seam would be a proposed harness change requiring
source correspondence, not an already available production callback.
One denied meter reservation is atomic; the compound
observer transaction does not roll back earlier accepted authorizations. P's
adapter charges the meter before `I2paFrozenObservationCensusV1::charge`; that
census writes its category before checking aggregate overflow. Do not import the
atomic meter theorem onto both stores.

For the coherent-state harness, establish initialization and preservation of
`c_r <= m_r` and `c_sum <= m_sum`, where census and meter charge the same category
and amount. Under these conditions a successful checked meter addition also
bounds the corresponding census additions, so the census-overflow-after-meter-
success branch is unreachable. This is the source-level argument to verify, not
an executed proof. Keep the existing deliberately inconsistent fixture (meter
aggregate zero, census aggregate `usize::MAX`) in a separately labeled defensive
harness. It checks meter-first/category-before-aggregate partial updates, no
rollback and failure latching; it does not establish that state is normally
reachable. The observer's charging path suppresses later callbacks after failure,
including a zero-amount charge. A successful zero-byte request can still enter
Clone. Successful arithmetic and unequal-length fast paths are not thereby
globally terminal.

Require source-bound controls for moved-before-charge work, swallowed rejection,
incorrect bytes, missing update and wrong error precedence. Positive must pass;
each negative must fail its intended property, not compilation, unsupported
semantics, timeout or an unrelated bound. Stop for unsupported dependencies,
unclosed instrumentation, vacuity, incomplete unwind or a changed contract.
Suitable counterexamples may become reviewed ordinary regressions through
experimental [concrete playback](https://model-checking.github.io/kani/reference/experimental/concrete-playback.html);
retain tool/options identity and rerun the resulting test natively. Playback of
non-panic UB is not an equivalent runtime-error test.

**Second, conditional subject:** once the real distinct initializer application
successor/validator exists, assemble individually valid children from owners A/B,
equal result shapes and a freshly reminted inconsistent enclosing application;
require exact rejection before publication. Include same-size association
mutation, role/occurrence mismatch and same initializer reached twice by one
owner (two structural occurrences, applications and operational events). Current
borrowed-entry checking is not that future admission API. Reuse the
[successor proposal](../audits/LOOM_INITIALIZER_ENTRY_ENCODING_PROPOSAL_2026-09-12.md)
and actual producers when implemented; do not manufacture them for a harness.
Later UL subjects are consume-and-borrow of the same lineage, affine duplication,
predecessor/root joins, loop-obligation rotation and failure after partial
transfer. These are separate short state machines after their actual authority
exists, not a symbolic execution of the entire compiler.

## 3. Near-term complementary work, selected by need

| Work order and when | Where/manner | Bounded acceptance and stop |
|---|---|---|
| nextest, alongside the next suitable focused suite | One existing enumerated compiler selection; archive one identified build, preserve matching source/fixtures, run selected groups with the existing single-heavy-stream policy | Exact nonzero test roster and expected pass/fail outcomes; archive/binary/source/command hashes; distinguish rebuild, fresh execution and historical replay. Wrong-source/empty-selection/failed-record replay controls reject misleading success claims. No assumed speedup: compare measured build/run overhead before expansion. |
| dhat, when an earlier-drop or assembly-to-core candidate exists | Separate profiling configuration on matched baseline/candidate fixtures and allocator; start before input-bundle construction and distinguish local coexistence from whole-invocation peak/total allocation, including rejection cleanup and retained V4 topology | Report total blocks/bytes, current/peak live bytes and blocks at peak bytes. Require independently enumerated owner checkpoints and unchanged intended semantic outcomes. If overlap remains, revise the lifetime hypothesis; never infer the universal logical-record reservation from measured heap. |
| Miri and cargo-careful, when runtime/unsafe boundaries change | Small allocator/destructor, partial-initialization, borrowed/owned wrapper, alignment and result-publication kernels; preserve native MSVC status/cleanup/ABI tests | Pin supported operations, target and checking mode; use known invalid-access/alignment/cleanup controls. Unsupported JIT/FFI is an omission, not a pass through a stub. Select only relevant kernels; neither tool becomes an every-commit matrix. |
| Proptest or Bolero plus mutation, after one stable validator contract | Generate valid semantic structures then alter exactly one relationship; shrink while preserving the intended validity/error class. Keep raw malformed bytes for actual external decode/parser boundaries | Deterministic seeds/minimized regressions, valid controls and exact wrong-owner/root/occurrence/whole-byte rejection. A mutant compilation failure is not a killed semantic fault. Start with one changed acceptance-critical module, not repository-wide scores. |

Nextest uses a process per test; serial execution does not make it the same
process model as a normal cargo-test binary. Inspect relevant process-global
counters, caches, allocator and initialization assumptions without presuming an
existing bug. Put compile/prepare, returned-authority drop, and a second compile/
prepare in **one test** when checking same-process repeated use. Compare performance
at matched process boundaries. [Execution model](https://nexte.st/docs/design/how-it-works/).
For this pilot disable automatic retries and preserve every attempt, especially
the first failure; an eventually green retry must not hide it. This is an
additional bounded experiment, not a silent replacement for the owning mandatory
test command.

Nextest archives omit project source by default; preserve it and required fixtures
explicitly. [Archive documentation](https://nexte.st/docs/ci-features/archiving/).
Experimental replay displays historical execution and normally exits zero when
display succeeds even if the recorded tests failed; it is not fresh test success.
[Replay documentation](https://nexte.st/docs/features/record-replay-rerun/replay/).
Portable recordings can retain sensitive output without automatic redaction:
review disclosure before sharing. [Recording documentation](https://nexte.st/docs/features/record-replay-rerun/portable-recordings/).
Keep applicable doctest execution separate.

`dhat::HeapStats::max_blocks` is the number of blocks at the peak-byte point,
not necessarily the independent maximum block count. It observes its allocator,
not all process, foreign or JIT memory. [HeapStats](https://docs.rs/dhat/latest/dhat/struct.HeapStats.html).
Measure two separate questions: was the selected local coexistence removed, and
did whole-invocation peak or total allocation change? Start before input-bundle
construction, checkpoint immediately before/after the proposed release, continue
through independent reconstruction, and measure after dropping returned authority.
An allocation retained by a successfully returned authority is not a leak merely
because it remains live at return. Select the smallest contract-preserving change
that removes a demonstrated unnecessary owner, not the change that merely looks
simplest; compare matched baseline/candidate measurements. The
[logical collection/live-owner account](../audits/LOOM_INITIALIZER_PRECONSTRUCTION_BOUND_2026-09-12.md)
still needs its complete symbolic coverage independently of profiling.

[Miri](https://github.com/rust-lang/miri/) and
[cargo-careful](https://github.com/RalfJung/cargo-careful) supply different
executed memory/runtime checks, not equivalent UB coverage. Kani itself lists
[aliasing/lifetime limitations](https://model-checking.github.io/kani/undefined-behaviour.html).
Review strict-provenance patterns when the actual runtime slice warrants it;
no automatic compiler/runtime rewrite is selected.
[Bolero](https://camshaft.github.io/bolero/) is an optional shared-engine approach
if duplicated harness effort appears; do not migrate established generators
solely for uniformity. Generic [cargo-mutants patterns](https://mutants.rs/mutants.html)
exclude unsafe functions and test code, so handcrafted semantic/runtime controls
remain necessary. Sampling, bounded exhaustive checking and inductive proof retain
different evidence labels.

## 4. Release provenance and tool-bundle triage

Before a tool refresh or public binary build, inventory exact compiler **and
verification-tool** lockfiles, selected target/features, binary digests and caches.
Use [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit) for
known RustSec advisories and [cargo-deny](https://embarkstudios.github.io/cargo-deny/)
for selected advisory/license/source/ban policies. Bind database date/digest and
each disposition; unavailable/stale advisory data is not a clean audit. A known
advisory fixture and wrong-version control must discriminate. Package-name
matching alone cannot establish local exposure or its absence.

The confirmed [supply-chain incident](https://blog.rust-lang.org/2026/08/20/supply-chain-attack-on-arrayref/)
justifies exact-version triage; no Loom affected/unaffected conclusion is made
here. The [Rust release notes](https://doc.rust-lang.org/releases.html) also
identify a 1.98.1 fix for 1.98.0 vtable miscompilation. Loom production remains
1.96.1 in the recorded baseline, while the isolated Verus receipt reports Rust
1.98.0 MSVC. A version string alone does not settle applicability. Distinguish:

| Compiler role | Applicability question |
|---|---|
| Compiler that built the verifier executable | Was affected generated code used to build the verifier itself? |
| Compiler/frontend bundled with the verifier | Does its translation/checking path use the affected behavior? |
| Compiler used for an extracted executable's native check | Does that separate executable check compile an affected construct? |

Inspect the specific trait/async configuration implicated by the
[reported vtable issue](https://github.com/rust-lang/rust/issues/161441); generic
use of dynamic dispatch alone does not establish exposure. Complete this triage
before expanded reliance on the bundle, and assess whether a supported corrected
bundle preserves required source/tool correspondence. Such a bundle would yield
newly identified results, not silently replace an old receipt. No completed
applicability finding or effect on these proof runs is claimed here. Do not
silently substitute a Rust toolchain beneath pinned Verus, automatically upgrade
production, or retroactively invalidate results without an applicable finding.
Unrelated V4EA work on the production toolchain need not wait for this triage.

For the selected public binary, pilot
[cargo-auditable](https://github.com/rust-secure-code/cargo-auditable) metadata
recovery and compare its exact dependency inventory with the producing build;
missing/wrong-artifact metadata must be visible. Embedded inventory supports
triage, not prevention of supply-chain attacks. Optional
[cargo-vet](https://mozilla.github.io/cargo-vet/) adoption can track trusted human
audits, deltas and explicit exemptions. Model-judged review is not human vetting
or an automatically trusted third-party audit. Do not create blanket exemptions
or new release claims from tool installation alone.

## 5. Later isolated proof comparison and watch items

After Foundation, or as explicitly selected nonblocking work, choose **one**
mostly pure real Rust helper (for example a finite relationship checker or
canonical ordering helper) and its closed dependency slice for
[`cargo hax into lean`](https://hax.cryspen.com/manual/lean/quick_start/).
The current route uses Charon/Aeneas; [tool management](https://hax.cryspen.com/manual/tools/)
can download dependencies lazily, so acquisition/pins must be explicit before
execution. Avoid unsafe/interior-mutability/runtime/JIT subjects initially.
Record extracted code, external models and handwritten theorem separately;
building the Lean project does not establish panic freedom. Require the named
theorem, source/extraction correspondence and an intended semantic negative,
then compare proof maintenance/rework cost with the existing Verus approach.
Stop on unsupported constructs or unjustified external assumptions. Do not adopt
multiple repo-wide production proof ecosystems from one successful extraction.

Rust-to-Lean implementation verification is the reverse direction from the
W4 Lean/mathlib-to-Loom mathematical importer. Neither experiment supplies the
other's interpretation/realization obligations or changes the Foundation route.

Keep [Polonius Alpha](https://blog.rust-lang.org/2026/08/04/enabling-polonius-alpha-on-nightly/),
the [next trait solver](https://blog.rust-lang.org/2026/08/21/enabling-next-solver-on-nightly/)
and [in-place initialization](https://blog.rust-lang.org/2026/05/18/project-goals-2026-04/)
as watch topics, not stable promises or selected APIs. Retain the broader
Beyond-`&` direction as watch-only, without an unverified timeline or API claim.
A future concrete
compatibility question may justify an isolated nightly check; stable production
does not move automatically, and improved borrowing does not prove shorter
allocation lifetimes. [Alerus](https://arxiv.org/abs/2607.12282) remains a possible
later probabilistic-sampler research lead, not an optimization/controller theorem.
The unrelated `tokio-rs/loom` concurrency tester is relevant only when actual
concurrent shared-state code supplies a subject. No periodic automation is created.

## 6. Common evidence contract and scheduling

Each selected work order names the real source/producer/consumer, exact claim,
structural bounds, target/width, tool/dependency/solver identities, assumptions,
commands, selected cfg/test branches and concrete instantiations, callback and
accounting dependency closure, positive and distinct negative roster, expected
diagnostic/property, cost budget and stop. Preserve first failures and raw output. Bind the selected
source before/after execution, including explicitly selected files under a
`target` directory; use unconditional fail-closed acceptance checks under normal,
`-O` and `-OO` Python. Nonzero negative runs are evidence to classify, not
automatically infrastructure failure or successful mutation detection.

The primary selects the next concrete card, owns one live repository writer and
one heavy build/test stream, and checks actual outcomes. A useful independent
documentation/source trace need not wait on that stream. Run the owning focused
profile for bounded edits and the mandatory final matrix once required; no tool
allows test deletion or waived gates by analogy. Missing authority, unsupported
semantics, wrong subject, zero selection, incomplete bounds, stale artifacts,
unjustified assumptions or changed canonical contracts stop the affected claim.
Do not let optional verification research delay an otherwise eligible W1-FND
increment or silently reopen CM/EA/V5/UL, initializer admission or quota policy.

Local method references above are historical references to the inspected O source
SHA-256
`1f008abe87de5269af3249d1989d9ab9fcb164821d7c074c2cb1845d55bb7178` and P source
`2161bb99324f8b80c6bb86d41058297153a2cb8f7c90932d02bf53f84e641f4e`.
These pins do not assert live-source identity after subsequent parent edits;
rebind the selected helper, adapter and caller before a pilot. The original plan
and supplied review cite the linked primary tool documentation; incorporating
that review is not a fresh tool check, local compatibility finding or execution
result.
