# EI17: adapter census repair, repeated-use regressions and Kani execution

Bounded development checkpoint, 2026-09-13. The adapter repair and Foundation
regressions are implemented; this is not independent acceptance, a complete
capacity bound, initializer successor admission, production V5/UL cutover or Git
publication. The [live roadmap](../roadmaps/LOOM_NEAR_TERM_EXECUTION_STATUS.md)
retains those separate boundaries. Exact external evidence is in the existing
September 9 visualization workspace's `ei17/` directory.

## Paired record census repair

P's authoritative and opposite-order traversals now count the source/target
values separately owned by `ProducerClassCensusRequestV1::Adapter`. The existing
nine-record baseline already includes that request aggregate; no duplicate
aggregate is added. The application request remains independently counted.
This follows the existing logical-value-record unit for independently owned
values. No storage representation, semantic rule, canonical encoding grammar,
byte/work accounting, constructor ceiling or admission reservation expression
changes. Numerical peak records can change on the affected subjects.

For `c = source_values.len() + target_values.len()` in one adapter census, frozen
semantic records increase by `c`, predecessor boundary 0 by `3c`, and later
boundaries 1–10 by `c` through their existing equations. Both traversals use their
own checked additions. This is not a physical heap measurement or a universal
closure argument for simultaneous owners.

Four new tests exercise UnitInsertion, UnitElision, ProductSpread and ProductGather
through actual D derivation/reconstruction. Before repair they fail at the exact
nested-record census: 12 versus 13 for the unit adapters and 16 versus 19 for the
product adapters. Including the outer bundle, these are 13 versus 14 and 17
versus 20. After repair all four pass unchanged. Count-only copies independently
remove the census-owned arrays while keeping the application intact, exposing
the required contribution rather than testing only paired-counter agreement.

The tests also check both stage counters, `usize::MAX` checked stage overflow,
and real P transactions at exact peak and one below. Exact peak preserves the
existing structured eligibility blocker; one below returns the exact peak-limit
error at SuccessfulSourceValidation. Both return the original typed semantic
source. V1 adapters still produce Blocked/unavailable outcomes: no successful
adapter admission is introduced. Existing direct and initializer regressions
remain in the selected roster.

The [bound account](LOOM_INITIALIZER_PRECONSTRUCTION_BOUND_2026-09-12.md) now marks
this narrow omission repaired. Complete temporary-owner, nested reconstruction,
source-owner and original/rebuilt V4 coverage remains open, followed by the
distinct initializer successor delta. No guessed multiplier is adopted.

## Same-process Foundation coverage

The public-source integration harness has nine tests, up from seven. New
success/rejection/success sequences cover a reused CompilerPipeline and a fresh
pipeline/session after the prior scope drops. They use different real source
programs, exact definition counts, full identity/evidence bytes and every public
EA census accessor. Unconstrained identity still fails at semantic signature
derivation without publishing an audit. Consuming LIR/backend/JIT requests retain
the exact UsageLinearity cutoff and completed EA payload.

These are same-process native regressions, not nextest process-isolation evidence,
an allocator/leak theorem or executed Foundation examples. No production pipeline
or public constructor changes occur in this track.

## Verification results and preservation

The default edit profile and additional focused checks pass **98 unique library
tests plus all 9 integration tests**, with one existing manual probe ignored.
Formatting, `cargo check --tests`, build, nonzero exact roster checks and scoped
whitespace pass. Full default/all-feature submission suites are owner-deferred,
not waived; no test was removed. Existing compiler warnings remain in raw output.

`pre-checks/verified-results.json` preserves the four intended old-counter failures
and nine Foundation passes. The first Python receipt checker expected whole-bundle
numbers where the Rust assertion excluded the outer bundle; the original checker
and output are retained, and exact nested counts were verified without changing
or rerunning the Rust negative tests. `post-checks/summary.json` binds the repaired
source, retained executables, complete selected outcomes and command outputs.

`before-source.json` binds the 752-file starting inventory. Only the declared EI17
code and documentary postimages may differ in `FINAL_VERIFICATION.json`; HEAD and
Git index remain unchanged. Frozen contracts, production cutoffs, source fixtures,
Cargo manifest/lock and predecessor acceptance records are preserved.

## Kani setup and claim boundary

WSL2 and Ubuntu 26.04 are installed with a dedicated unprivileged `loomverify`
account. Linux Rust 1.96.1 and Kani 0.67.0 are separately installed; Windows MSVC
and production dependencies are unchanged. The first full-crate check failed
before proof: Kani's bundled rustc 1.93.0-nightly is below locked Cranelift 0.133.1's
1.94 requirement. This is a compile/toolchain block, not a counterexample. No
dependency downgrade or ignored-MSRV workaround was applied.

The separately selected level-1 extraction preserves exact observer and harness
files. Its only semantic adapter is a two-unit-variant projection of the actual
27-variant I1Error. Correspondence is limited to Result branching/equality for
ObservationInterrupted and CanonicalLengthOverflow, the only variants referenced
by those two files. Integrated enum identity/layout/ABI, thiserror behavior,
omitted variants, compiler callers and Windows behavior are excluded. Real
Rc/RefCell, boxed callbacks, Vec and the concrete Clone witness remain unstubbed.

The first external slice pack failed compilation because its explicit module-path
attribute redirected child lookup. Cargo also normalized one extra terminal blank
line in its dependency-free lockfile. Exact first outputs and the immutable worker
pack are retained. Neither is a proof result or a repository-source change.

The corrected slice compiles and enumerates all five exact qualified harnesses.
Its unsupported-construct warning says verification will fail **if reached**;
enumeration alone does not establish a reached failure. The root execution wrapper
retains that warning, selects the exact enumerated name, enables Kani's required
`-Z unstable-options` for `--run-sanity-checks`, and refreshes source timestamps
between subjects so a copied historical timestamp cannot justify cached evidence.
No safety or unwinding check is disabled. The original missing-switch CLI failure
is preserved separately from solver execution.

The real Clone-sequencing run hit its 300-second cap; the smaller checked-add run
hit its 60-second cap. Both terminated with incomplete solver output and restored
exact slice bytes. **Zero completed Kani proofs or counterexamples are claimed.**
Intermediate SAT messages lack a completed mapped-property result and do not
establish either. The other three positives and all four controls remain unrun;
no full positive/control roster or unwind completeness was demonstrated. The
Clone solve reached roughly 9.3 million variables/48.6 million clauses, motivating
bounded harness-cost diagnosis before further expansion, not weakened predicates.

`kani-disposition.json`, `slice-first-inventory.json` and
`slice-final-inventory.json` retain the actual distinctions, exact tool/subject
receipts and raw output. Compiler work need not wait for another optional proof
attempt. Do not infer proof from prepared harnesses, enumeration,
native passes or a generic zero exit. Helper sequencing does not establish real
P meter/census composition, production caller byte sufficiency, arbitrary Clone,
or whole-compiler correctness. No test retirement follows from this increment.

The delegation record preserves first-delivery runner defects separately from
the corrected overlay and tool/solver limitations. Both the module-path defect
and missing sanity switch are attributable to delivered runner code; the unrelated
full-crate MSRV block and bounded solver timeouts are not assigned model defects.
Assessments remain primary model judgments in the external spool; shared-log
append is pending. The other workers' code/trace deliveries and root's verification
are likewise source-bound, not independent acceptance.
