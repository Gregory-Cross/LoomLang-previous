# EI37: make_adder byte denial and native disposition

Status: bounded diagnostic; production optimization **not selected**. EI36 is
accepted on `bde0b34379ada96c651def4614a385a5ce0514bf2dfb21ef2afd33cffb8a94c2`.
The EntryV1, EI33 baseline reservation and EI22 EA acceptances remain closed at
their reviewed scopes. All limits, the 8 MiB acquisition policy, canonical
grammars, independent validation and production stopping point are unchanged.

## Endpoint and first denial

Run the unchanged `tests/fixtures/lir/make_adder.loom` through the real private
Entry session, with and without the transaction-local diagnostic. Both reject
at SuccessfulSourceValidation, restore the exact source, contain no sealed
Blocked artifact and have equal complete terminal counter vectors.

At the existing post-D boundary the actual native variant is **Blocked**, with
exactly one blocker kind: **OpenAdmissionAuthorityMissing**. This observes the
already constructed native value; it neither reconstructs another outcome nor
short-circuits the remaining validation. A fully validated P Blocked artifact
has still not been returned. Do not read `blocked: false` as no native blockers.

The first denied authorization is a CanonicalByteRead of **441,189**, after
**133,927,164** source-byte charges; the unchanged ceiling is **134,217,728**.
The 290,564 remaining allowance is 150,625 below this request, not a bound on
all remaining work. The failed atomic request changes no counter. Canonical
output is 109,401,860; aggregate work is 243,487,609. These are logical counters,
not physical bytes or elapsed-time measurements. The accepted reservation
32,148 describes a separate resource and is not the remaining byte allowance.

The generic denial is `StableCanonicalIdentityV1::validate_observed`. The
resolved scratch call stack identifies the EntryV1 `CandidateProtocolMeetRootV1`
validation at `derive_native_with_order_selected_observed`'s `meets.root`
check, entered by `independently_validate_native_i2b_d_selected_observed`'s
reverse native replay. Baseline caller confirmation is recorded with the final
diagnostic execution. This is a digest read of an existing meet root, not a
comparison-denial event or new semantic-object materialization at that point.

## Publication counterfactual, not a repository implementation

An external disposable copy preserves the complete body input and root result
and retains intermediate results for every target-query form in the inspected
A transfer: Inl/Inr, Primitive/Constant, Eval/ApplyStatic/TailRec, Iterate and
Drop. Other intermediate results are skipped **before materialization**. No
global semantic objects are deleted after publication and no required missing
result is replaced by NonCallable. Indexed capture remains excluded.

| Observation | Accepted producer plus tracing | Scratch sparse producer |
| --- | ---: | ---: |
| Semantic objects | 79 | 58 |
| Projection result records | 23 | 10 |
| Source bytes before same denial | 133,927,164 | 133,838,220 |
| Canonical output bytes | 109,401,860 | 109,343,165 |
| First denied read | 441,189 | 441,189 |
| Native blocker | OpenAdmissionAuthorityMissing | OpenAdmissionAuthorityMissing |
| Returned result | Resource rejection, exact restoration | Same |

This saves 88,944 source-byte charges at the same stopping operation (about
0.066% of the ceiling), but is still 61,681 short of that one request. The
scratch test executes to its actual resource-rejection endpoint; it does not
show completion of the unexecuted suffix or prove all future savings. It is
not a source-table/identity-preserving change and was not promoted to the repo.
Its two-file scratch delta and exact source manifest are retained externally.
Only this source was executed under the sparse counterfactual; it is not a
validated general publication successor or a new accepted body-handoff scope.

## Disposition and next bounded work

Leave sparse publication alone for this capacity task: it does not resolve the
observed interruption. No resource increase, accounting discount, unconditional
digest-check deletion or Open-admission workaround is selected.

The next useful investigation is the exact EntryV1 reverse-replay input boundary:
which validations of the *same immutable meet/predecessor subject* have already
completed in this invocation, and which must still be performed independently.
Any proposed checked-input reuse must bind the actual module, mode, complete
predecessor fields and consumed roots; equal shapes, matching digests or an
earlier accepting stage are not interchangeable authority. Keep reverse
reconstruction and equality of its complete result. A missed quota by 150,625
does not prove that saving only this check would finish the path. Identify the
remaining suffix costs and concrete consumer changes before selecting a repair.
This diagnostic does not reopen the frozen D validator for production edits.

## Evidence and verification scope

External evidence lives under the task visualization workspace's `ei37/`:
accepted before-source and all preimages, the received review/verified check
archive, source-bound executable runs, first-denial receipts and the isolated
`sparse-experiment/`. The copied-executable first caller run lacked adjacent PDB
symbols and printed unknown frames; it is not caller evidence. The run harness
now preserves matching debug symbols. An initial probe compile used the wrapper
where the native value was required; the corrected hook explicitly reads
`frozen.native`. An exploratory broad report reached a historical sealer-report
assertion; the final narrow diagnostic uses no such report and skips no compiler
validation. These exploratory failures are retained, not counted as passes.

The first attempted final run (`final-caller/`, interrupted `edit-gates/`) reused
the scratch executable through a shared Cargo target. Its 58-object population
exposed the mismatch; those runs are **invalid as main-source evidence**. Stop
the owned run, clean only Loom's generated package artifacts, require a fresh
main compilation, preserve matching symbols and check the 79-object/23-result
population and original terminal counters. `verified-caller/` and
`edit-gates-verified/` are the corrected evidence. Future scratch runs use their
own target directory. No source reset, index change or compiler repair resulted
from this build-cache issue.

Verification profile: **edit**, plus the paired first-denial source test.
Owning full review suites are not rerun for this diagnostic-only investigation;
their accepted EI36 receipts remain on EI36, not this newer subject. This is not
a submission-ready production repair or independent acceptance. Final edit-gate
outcomes are recorded in the external source-bound receipts.
