# EI59: private I3-C EA-4-A provenance and disposition

Status: accepted at the selected bounded private scope by the owner on
2026-09-28. Both entry-validation findings and the EA-4-A review hold are closed.
This is the first
private EA-4 transaction stage, not completion of I3-C or production finalization.

## Owner direction and entry

After accepting the corrected finite C V2 implementation, the owner asked:
“Ok what's next on the roadmap? need any guidance? if not proceed with development”.
The next specified slice is private I3-C, beginning with EA-4-A under sections
10, 19 and 20 of the
[frozen cutover contract](../compiler/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md)
and section 16 of the [EA-4 finalization contract](../compiler/EFFECT_AUDIT_EA4_FINALIZATION.md).
That direction resumes this bounded development. It does not reopen the
[accepted C V2 findings](LOOM_EI58_C_V2_SOURCE_REVIEW_ACCEPTANCE.md) or adopt a new
explicit-claim producer, admission policy, quota, or production route.

Entry HEAD remains `78702e9750f7393d3c5b6863a22cc1588bf8d4d5`; entry inventory is
`9f166964aabf25782bc0515c1a9d867db1efdbf73c121da6b9089fd1879c6f4a` (874 files).
The latter includes the documentary C V2 acceptance; its compiler source is the
accepted `5353979219945e329b152d41a8630a23a3e0b75662c4251e9405b1eb1ff6c6d2`
subject. Existing dirty changes and the real Git index are preserved.

## Owning transition and shared semantics

`Endpoint::begin_finalization` consumes the checked private V5 EA-3E owner.
The private `Session` retains that exact owner, a reconstructed origin registry,
disposition inventory, and transaction identity. Its only installed consuming
operation returns the same Endpoint. A failure returns the immediate Endpoint,
including spent EA-4 quotas and inherited Scope work. No completed behavior,
discharge, evidence manifest, EffectAudited identity or phase-consumable EA4A-ready
type is published.

The exhaustive origin classification, frozen producer/verifier mapping, claim
shape classifier and EA-4-A resource table now live in shared
`effect_resolution/finalization_rules.rs`. V4 calls the same rules and retains
its canonical encoding. V5 records the frozen production producer census
separately from its own route, which has no explicit-claim producer. The
preparation request dispatch is exhaustive: a future request variant must make
an explicit source-profile decision. The sticky rejection of supplied claims
remains unchanged.

The admitted profile therefore has empty explicit declarations, uses,
declaration preimages, dispositions, unused declarations, classifications and
policy outcomes. These are consequences of reconstructing the sealed absence
profile; an empty pending-obligation list is not used as their authority.
Every retained behavioral call occurrence must still appear exactly once in the
EA-2 structural census. Targets are rederived and compared completely with
retained EA-3 targets. The independent pass reverses structural enumeration and
uses SCC relation membership rather than the construction pass's global scan.

EA-4 entry retains the semantic/completeness gate, checks the retained overlay's
complete encoding against its stored identity, and releases that temporary
before independently reconstructing the complete EA-3E overlay. It compares the
complete child applicability Identity and reconstructed outer identity. Stale
or rehashed facts/outcomes and child metadata drift are rejected at entry.

## Canonical grammar

The four new domains begin `LOOM\0EFFECT_AUDIT\0` and end `\0V1`:

| Domain suffix | Payload after the domain and little-endian u16 version 1 |
| --- | --- |
| `V5_EA4A_ORIGIN_REGISTRY` | u64 row count; five rows ordered by exhaustive origin tag, each containing origin, frozen production reachability, V5 producer absence (0), verifier availability, and completed-profile tag (1) |
| `V5_EA4A_MAXIMAL_UNKNOWN` | Three u64-length-framed complete byte strings: stable source owner, source occurrence, semantic protocol |
| `V5_EA4A_DISPOSITION_INVENTORY` | Framed checked bounds-profile identity; u64 complete call count; seven zero u64 table counts in the order named above; u64 observation count followed by framed sorted-unique observation identities |
| `PRIVATE_V5_EA4A_TRANSACTION` | Framed complete source binding, retained EA-3E identity, origin-registry identity, disposition-inventory identity |

All framing is the existing checked u64 little-endian framing. Local observation
identities use occurrence-sensitive behavioral authority; no arena index, global
source root, V4 bytes, counter or resource allowance seeds them. The outer
transaction deliberately binds the exact owning source. This is not the future
V5 EffectAudited program grammar.

## Work, ownership and refusal

The existing EA-4-A population limits remain unchanged. Every owned buffer,
copy, hash input, comparison, lookup and traversal uses the retained Scope's
checked accounting. An inline work window at that reservation boundary enforces
one cumulative 268,435,456 aggregate allowance across construction and checking,
plus the separate 134,217,728 independent allowance, before each operation.
All seven Scope work categories are covered. Existing smaller Scope limits
remain effective. The expanded inline bookkeeping is included in the existing
`METER_PAYLOAD` reservation before allocation.

The window closes after each attempt; its spent amounts persist in the owner.
A retry receives only the remaining allowance and cannot change the selected
EA-4 quota table. Resource refusal releases temporary buffers and preserves the
immediate source and already-spent work. Independent construction, retained
local records, the second outer assembly, and full comparisons are charged at
their actual operations.

## Open scope and evidence boundary

The installed P route rejects every unadmitted Open dependency with sealed
Blocked authority. This change does not create a positive owning Open route.
Its borrowed observation encoder is tested against the real rejected
`make_adder.loom` source, including canonical bytes, occurrence-key sensitivity,
missing/duplicate census controls and exact/one-short observation allowances.
That is record-level evidence only; no P candidate, Endpoint or Session is
fabricated for Open.

Owning tests cover empty/scalar/known-call inputs, accepted C V2 two-owner
Option/Vector traversals and Iterate on the explicit 512 KiB test stack. Controls
exercise source recovery at every new checkpoint, sticky quotas, rehashed
registry/inventory/population and endpoint mutations, actual-stage population
limits, checked arithmetic, and combined/independent work windows. Work-window
boundary expectations enumerate the named operations rather than reading the
meter's emitted total.

## Original submission verification (historical)

The original submission native matrix binds inventory
`46f8cf22b1d6b4962942405e4534d1a70aa65733a03f69f7b4cda8f4eae27d74`. Every Cargo build used the mandatory source-bound
isolation guard and a fresh external target. Configuration: Rust
1.96.1-x86_64-pc-windows-gnu, locked/offline dependencies, two build jobs, opt1,
debug0, debug assertions and overflow checks, and serial test execution.

| Check | Observed result |
| --- | --- |
| New EA-4-A owning, mutation, resource and record controls | 11 passed in the focused run and both full profiles |
| All targets | 1,692 passed; 2 ignored; no failures |
| All features, including Cargo's doctests | 2,107 passed (including 11 doctests); 3 ignored; no failures |
| Required manual P admission probe | Passed separately against the exact final-source default executable |
| `cargo check --all-features` | Passed |
| `cargo fmt --all -- --check` | Passed |
| `git diff --check` | Passed |
| Specification compatibility manifest | Historical exit 1 remains a nonpass |
| `git show --check --oneline HEAD` | Historical exit 2 remains a nonpass |

The two default ignores are the manual P admission probe and the real
16,384-owner whole-route observation. The former was explicitly run; the latter
remains unrun. The extra all-feature ignore is the manual categorical optimizer
benchmark. No large-route, performance, Kani, Verus or general opt0 stack-safety
claim follows. Native warnings and the two historical nonzero results remain in
the supplied logs; none is relabeled as a pass.

The earlier focused run on inventory
`30b247bba60fc3a0d5b4c0218b34549b332efe2cc3ed0f00a7e729f99290b3cd`
passed 11 new controls, 65 V4 EA-4-A controls, 44 private EA-3 controls, 18 selected
C V2 controls, 152 P tests (one ignored), production preservation, and the
explicitly run admission probe. These groups overlap and are not summed as
unique tests. Original per-file newline conventions were then restored without
changing Rust tokens; both final full profiles above rebuilt that exact
postimage. The initial test-only borrow error and its successful correction are
preserved in the intermediate evidence.

The read-only source investigation's two initial findings were corrected before
the passing native subject: cumulative A+I work, and full endpoint
reconstruction. Its closing source inspection found no further concrete blocker
in the assigned bounded scope. It is not checkpoint acceptance.

The original submission added only this verification narrative and the live-roadmap
status to the tested inventory. The evidence package records that exact
documentary delta and confirms every other inventoried file, including all Rust
inputs and Cargo.lock, is unchanged. It includes the complete source inventory,
command/executable bindings, preserved logs, a narrow patch from the accepted
entry subject, and the cumulative HEAD patch with exact forward/reverse checks.

The review archive is kept privately at
`C:\Users\grego\.codex\reviews\Loom\2026-09-27-EI59-EA4A\LOOM-EI59-EA4A-REVIEW.zip`.
Its external checksum and final inventory identify the documentary postimage;
neither rewrites the native execution subject or grants acceptance.

## Entry-consistency correction after source review

R1 held the original EA-4-A submission because its retained endpoint facts and
outcomes could disagree with an unchanged outer identity. R2 retained that hold
and identified the adjacent applicability Identity metadata gap. Their scope is
the submitted inventory
`d5f7cc7a870ff8114bf858051f114fa8186c833094d9a0e236002a247c61aff7`
(878 files), archive SHA-256
`f3b309fbe8a8ccdb9e175224a3615c26366d33ba3ea6210fbc182c5b04b38dfe`.
The original package and supplied reviews remain preserved. Neither review
claimed native reproduction of the proposed mutations.

The corrected `validate_endpoint` keeps the existing semantic/completeness gate,
encodes the complete retained overlay and compares it with its stored identity,
then drops that temporary encoding before independent construction. It compares
the reconstructed applicability Identity's domain, complete bytes and digest
with the retained child, then performs the existing reconstructed outer-identity
comparison. The repair is confined to this entry function; existing encoders,
canonical grammars, quotas, producer policy and ownership types are unchanged.
The existing independent Scope and installed work window charge each added
encoding, hash, comparison and prepaid cleanup at the operation. There is no
new Scope, duplicate debit, quota refund or EA-3E counter rewrite.

The extended mutation control covers row continuation and outcome execution
with both unchanged and rebuilt outer identities, plus child digest-only and
domain-only corruption with both byte strings fixed. All six cases require the
specific integrity error before `checkpoint(0)`: respectively
`V3 independent encoding`, `V3 fingerprint`, and `V3 domain`. Each inspects the
returned immediate Endpoint's facts, outcomes, child and outer identity fields,
and construction counters before recovery to P. Temporary live payload returns
to its starting amount, A-lane work stays unchanged, and spent independent work
persists in both the inherited meter and EA-4 window totals.

Valid owning controls preserve endpoint bytes and compare complete transaction
identity fields with the unchanged disposition/transaction builders before
entry. EA-3E construction counters remain unchanged. The additional resource
control separately enumerates empty-endpoint canonical fields, growth copies,
hash reads, complete comparisons and prepaid drops. Exact aggregate and
independent allowances complete the retained encoding/comparison and child
comparison; one-short stops at their final fingerprint comparison after domain
and complete bytes were compared. An owning-entry control permits the complete
semantic gate and first retained-buffer allocation, then refuses the first
append, retaining the immediate owner and spent work. Existing unknown/control
coordinate and nonsemantic construction-work controls remain intact.

Corrected-source verification binds `e6734b6b88d0ea927923a0d93d092c57fd156281d9eb95c91a065cc5efbe4208`. It uses the same pinned GNU,
locked/offline, opt1/debug0, assertions/overflow, two-job, serial-test profile as
the original submission, with fresh source-bound external build targets.

| Corrected-subject check | Observed result |
| --- | --- |
| EA-4-A controls | 12 passed, including all six entry mutants and new resource boundaries |
| Focused retained-route controls | V4 EA-4-A, private EA-3, C V2, P, production preservation and explicit manual admission probe passed; group counts overlap |
| All targets | 1,693 passed; 2 ignored; no failures |
| All features, including doctests | 2,108 passed; 3 ignored; no failures |
| Check all features, formatting, working diff whitespace | Passed |
| Specification compatibility manifest | Historical exit 1 remains a nonpass |
| HEAD whitespace | Historical exit 2 remains a nonpass |

The ignored whole-route observation and optimizer benchmark remain unrun; the
manual P admission probe was explicitly run. Warnings remain in the logs. No
new Kani/Verus, large-route, physical-performance or opt0 stack-safety execution
is claimed. The earlier task-specific C V2 targeted profile is not presented
as an EA-4-A matrix waiver. The existing EA-4-A review profile was rerun once
against the stable correction after targeted tests passed.


Final documentation changes are separately enumerated against this execution
inventory; all Rust sources, manifests and Cargo.lock are byte-identical. The corrected
package includes all 878 source files, exact five-path repair pre/postimages,
the narrow patch from the held submission and cumulative patch from unchanged
HEAD, forward/reverse checks, supplied reviews, command/log/executable bindings
and final inventory. It is stored at
`C:\Users\grego\.codex\reviews\Loom\2026-09-27-EI59-ENTRY-REPAIR\LOOM-EI59-ENTRY-REPAIR-REVIEW.zip`.

This correction was submitted to the existing EA-4-A source-review checkpoint.
The owner subsequently closed that hold in the acceptance below. EA-4-B is the
selected next slice; no further entry repair, semantic adoption decision or
intermediate review round is required by these findings. Accepted C V2,
EI53, large-route obligations and production routing retain their prior scope.

## Source-review acceptance and continuation (2026-09-28)

The owner accepts the corrected EI59 EA-4-A implementation at its selected
bounded private scope on final source inventory
`d47259419fbebc0556ebe18d90fef5667c3505d8b488e57a5be7646a6ec817f0`.
The preserved delivered archive has SHA-256
`f231dc6ae7d9b5a9134998fa53b8a7e40136fac00d412773bfe99d777b49389e`.
Both retained-overlay and child-identity findings are resolved; the review hold
is closed. The owner explicitly instructs recording acceptance and proceeding
to the already selected private EA-4-B completed-behavior slice.

The supplied review reports independent verification of all 999 manifest-bound
members and 878 source files, the held predecessor, exact five-path and 34-path
patch round trips, command/log/Cargo-artifact bindings, and seven Python controls
under normal Python, `-O` and `-OO`. Its reconciled supplied native results are
12 EA-4-A controls, 1,693 all-targets passes and 2,108 all-feature passes. The
reviewer did not rerun Rust or native executables; those remain supplied
source-bound evidence. Ignored tests and both historical nonpasses retain their
recorded dispositions. This documentary acceptance is not a new native run.

## Remaining completion boundary

EA-4-A is accepted; EA-4-B is authorized as a private transaction stage with its
existing completed-behavior obligations and subsequent bounded review. This does
not complete I3-C or authorize EA-4-C final validation/publication, I3-D
operational equivalence or I3-E production cutover. No new gate is introduced.
EI53 and both unchanged real 16,384-owner routes remain separate unfinished
obligations required before I3-E. No unrestricted I3-B/capacity completion,
UsageLinearity, target/backend progress, public-repository update, commit, push,
tag or freeze is claimed. The preserved migration archive is unchanged.
