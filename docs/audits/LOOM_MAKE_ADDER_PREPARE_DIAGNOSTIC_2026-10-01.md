# make_adder preparation diagnostic — 2026-10-01

## Disposition

The unchanged owning `i3c_ea4a_blocked_open_source_tests_borrowed_record_only`
test fails because P exhausts its source-canonical-byte allowance during D's
V4-correspondence root mint. This is now a native first-refusal observation,
not an inference from the outer `FrozenSourceDerivation` stage. The immediate
return contains no sealed Blocked owner. Its expected `EligibilityValidation`
assertion remains a failure; the later borrowed unknown-record controls are
NOT RUN. No quota, fixture, assertion or production Rust was changed.

This resolves the requested diagnosis, not the capacity regression. It precedes
I3-A/S4, so it does not reopen EI84's accepted S4 or genuine `forward_call`
comparison. No predecessor bisect was performed; this observation does not prove
the failure unrelated to earlier EI80 changes.

## Exact subject and operation

All live Rust matched accepted EI84 inventory
`a0f11012f33684531e7b3b06e12a3249ace566659aab3d2abfde89622e704cdc`.
Two isolated diagnostic source inventories were built:

- Error exposure: `416d9901659581c9b46a4ffb0d0ff7f6d8e3a2839c007500a11d811e4a4fa835`.
- Existing first-denial observer attached to the same test:
  `817941d20033c215cde8f772ced13d4622eca8ffafae35c9604d0d222758e86e`.

Both used the original absolute `tests/fixtures/lir/make_adder.loom` path and
bytes (SHA-256 `cb011b660a53bbe676553af4aea12583a88a8161875ad5dbb9e4bab10768ff3e`),
EntryV1, invocation compatibility V1, unchanged defaults, the original
LoomRegression/Main context and the original 512 KiB test worker. Scratch path
relocation was not allowed to silently change the source identity. Instrumented
source and native observations remain distinct from an unmodified-source pass.

The observed call chain is `AuthenticatedFrozenInputs::derive` through
`derive_with_order_selected_observed`,
`compare_native_i2b_d_with_v4_selected_observed`,
`V4CorrespondenceRootV1::mint_selected`, `mint_observed`, and `I1Session::mint`.
The refused charge is `CanonicalByteRead` immediately before hashing the domain
and complete newly minted bytes (`usage_linearity_handoff_v5.rs:660`). It is
not an allocation failure or a failed semantic comparison.

The source establishes that this mint follows both structural and complete-byte
V4/native projection comparisons in the same function. It does not establish
the later operational I3-D result or successful P publication.

| Source canonical bytes | Amount |
|---|---:|
| Already charged | 134,109,764 |
| Unchanged allowance | 134,217,728 |
| Remaining before refusal | 107,964 |
| Refused request | 1,172,429 |
| Charged prefix plus this request | 135,282,193 |
| Shortfall at this operation alone | 1,064,465 |

The refused request was not charged. Before it, canonical output is 116,132,297,
source records 22,134, ordering work 12,966, reconstruction work 60,241 and
aggregate work 250,337,402. These are retained prefix observations, not complete
route bounds. The unexecuted suffix and subsequent constraints remain unknown;
saving 1,064,465 bytes alone is not a demonstrated complete repair.
Here "source canonical bytes" is the logical authority-read counter, not bytes
read from a source file. The absent post-D diagnostic disposition does not imply
that no internal native outcome had been constructed before the failure.

## Verification and follow-up

Each build enumerated and ran exactly the original test, serially. Both runs
report zero passes, one failure, exit 101. The second captured the existing
first-denial observer and backtrace without changing accounting. GNU 1.96.1,
locked/offline, opt1/debug0, assertions/overflow checks and 16 build jobs were
retained. Sequential fresh builds took 227.9 and 225.6 seconds. System samples
peaked at 83% and 84% physical load, with minimum physical availability
2,693,308,416 and 2,532,925,440 bytes; neither configured sustained warning fired.
These samples measure neither paging nor UI responsiveness, and are no speedup
claim. All-targets and all-features are NOT RUN.
Added printing and backtrace capture can affect physical allocation and timing;
this instrumented run is not an unmodified-source performance baseline.

Evidence, instrumented snapshots, patches, command/artifact bindings and
`RESULT.json` are external at
`C:\Users\grego\.codex\reviews\2026-10-01-MAKE-ADDER-DIAGNOSTIC`.
The final diagnostic executable SHA-256 is
`d644eac64a252a76c23495438f6d64d5e6768fe9af1d83bf31155b53da150c9b`.
The runner checked live source, HEAD, index, Cargo.lock and fixture preservation
around both builds/tests. The migration archive was untouched.

Carry this source-bound case into the complete D/P capacity and B12 accounting
work. Do not remove the correspondence check before replacing its authority and
acquisition bounds; do not increase limits, shorten the fixture, reset counters
or weaken the expected gate. Re-execute this owning test after an applicable
complete correction. Its required borrowed-record execution remains open.
EI53, both real large routes, completed-route capacity, UsageLinearity and I3-E
retain their separate boundaries. A private Git checkpoint records work; it
grants no additional acceptance or cutover.
