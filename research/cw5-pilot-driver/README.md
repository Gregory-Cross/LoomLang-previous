# CW5 pilot driver R4: exact Development profile and static qualification

Standalone reference research crate. Its first executable entry performs PD-5
static qualification. It is separate from the Loom compiler, optional SRE mode,
LoomLab metaprogram and operational wire receiver.

APPROVED_DEVELOPMENT_PROFILE.txt contains all 80 selected keys: six morning owner
selections, 62 conditionally approved and independently reviewed proposals,
eight HELD D5 fields and four NOT_APPLICABLE_EXPOSED_DEVELOPMENT fields. Five
post-build fields remain explicit placeholders. Fill those mechanically in a
separate external profile; never overwrite the compiled template or rebuild
with those filled bytes.

The CLI reconstructs the approved profile from its compiled template and this
process's exact executable path, full executable SHA-256, observed Rust layouts
and seven actual argv strings. It compares the complete profile by SHA-256 and
checks its `.custody` receipt against the same observations and fixed owner and
review roots. Changed values, missing bindings, wrong custody and other modes
produce typed refusals. Strings alone grant no authority. Only the sealed
capability permits static qualification.

Observation-only command after the writer's authorized build:

    ABSOLUTE_EXECUTABLE --binding-layout

Static-only invocation after binding:

    ABSOLUTE_EXECUTABLE --profile ABSOLUTE_PROFILE --profile-cap-bytes 65536 --artifact-cap-bytes 268435456

The probe emits exact executable path/hash and two target layout rows. The
writer supplies that frozen output to `bind_profile.py`, with a fresh absolute
profile path. The binder emits PROFILE and PROFILE.custody and runs no
executable. Argv boundaries use U+001F, without spelling or path normalization.
POST_BUILD_BINDING.md and RUN_CARD_DRAFT.md in the outside delivery define the
writer's verification and external receipt.

The register contains 33 entries: Zero3 terminal control and 16 policies each
for Line8 and Cycles8. These include seed-only, all-start nearest neighbor, all
eight individual starts with two-opt, multistart two-opt, both price schedules,
and checked conventional certificates with multipliers 1 and 7. Multiplier 7
is a separately registered qualification operand. The approved profile's
conventional_multipliers remains 1. Every entry owns a fresh original,
controller, meters, workspace, prices and proof population. Losers, refusals,
terminal results and not-run slots all remain in the receipt.

The complete register precedes every attempt record in the export. Missing or
relabeled slots invalidate complete export. A request-frozen event containing
Some(RequestEvidence) carries the complete original and claim for replay. A
refusal before attachment retains its failure and paid prefix, with mathematical
replay INCOMPLETE_PRE_Q. Administrative rows alone prove neither disposition.

Producing this receipt grants no policy-adequacy, nonterminal PD-6, PASS or
performance claim. Codex C reviews the actual checked facts. A strong candidate
may close a case: retain the terminal result. The public 37-slot S/U/M batch and
generic Development run_attempt remain LaunchHeld pending their PD-6 boundary.

StdHost observes elapsed time only. CPU, uncertainty, physical process-tree
memory, transport, physical release and sink durability stay NOT_OBSERVED.
The selected 60-second horizon and 5-second checker deadline reject late receipt
on return, with no kill or hard-containment claim. Qualification uses the
selected batch allowance separately from the later pilot batch.

Kernel, driver, adapter, checker, source-binding and export ledgers retain their
own units and failed prefixes. Two final event slots and cleanup work are
reserved before entry. The logical storage envelope covers all retained logs;
allocator overhead and peak RAM remain unobserved. Cold build/load, layout
probe, binding, qualification, later pilot, review and export each belong once
in the external receipt. All-in physical costs remain INCOMPLETE.

Export borrows evidence and measures/precharges its second pass. Byte or work
refusal writes nothing; I/O failure retains the paid prefix without consuming
the report. This research trace is not a trusted operational decoder or
authority publication. Apply after independent review. Rust type/borrow/link
checks and all native controls are NOT RUN by this outside author. Claude B
owns build, binding, static execution and sealing. Root Cargo.lock, dependency
fetch, compiler cutover and held-case execution are outside this patch.
