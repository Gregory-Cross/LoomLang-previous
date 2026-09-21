# EI57: checked private call and recursive resolution

Date: 2026-09-19. Status: implemented and verified at the bounded private
call/recursive-resolution scope. This is an actual
private EA-3A/C result, not independent acceptance, completed I3-B or EA-4.

Scope remains the selected [EI54 private lifecycle](LOOM_EI54_PRIVATE_I3B_LIFECYCLE_DISPOSITION.md),
continuing the owning [EI56 preparation / EA-2 result](LOOM_EI56_SEALED_PREPARATION_AND_EA2.md).
The supplied review authorizes continuation at report level; it expressly did
not inspect EI56's changed Rust or raw execution receipts.

## Result and boundary

The owning checked EA-2 result now resolves direct/closed calls and finite
recursive equations using the accepted V3 SCC membership and sink-first order.
It retains its complete predecessor; no V4 structure or owning tree is rebuilt.
Flat rows are calculated in reverse preorder while their stored child links
select execution order. The independent calculation follows explicit child-link
postorder and component-owned relation groups instead of the builder's global
relation scans. Both use the same sequence/choice/recursive/unknown semantic
kernel as the existing production resolver.

Known callee bodies contribute without explicit bounds. Initializer calls select
the actual initializer body despite absence of a callable protocol; they do not
invoke the returned callable. An unresolved dependency is maximal unknown, not
empty. Internal SCC references retain exact member equations and conservative
failure closure; finite analysis never proves recursive program termination.

Traversal and Iterate currently reject with `EA-3D control resolution required`
and return the complete EA-2 owner. The existing D control and E endpoint rules
are the next connection, not replaced by generic repeats or guessed summaries.
No public V5 cutover, final EffectAudited artifact, I3-C/D/E implementation,
UsageLinearity, EI53 change or capacity completion follows.

The default executable's new account observations are:

| Existing/extended source | Definitions | EA-3 combined work | EA-3 peak logical bytes |
| --- | ---: | ---: | ---: |
| `compose_order` | 2 | 1,825,823 | 597,528 |
| `forward_call` | 5 | 12,249,239 | 4,571,555 |
| Real-inference initializer | 4 | 2,999,638 | 1,016,278 |
| Checked-negation callee chain | 3 | 5,082,591 | 1,811,956 |
| Recursive checked-negation cycle | 3 | 6,829,591 | 2,582,913 |

These are source-bound logical observations, not timings or physical-memory
measurements. Predecessor and input-query accounts remain separately retained.

## Ownership, identities and resources

One EA-3 account is installed on the EA-2 owner and retained across success,
failure and retry. It is not reset per SCC; a retry with changed caps rejects.
Construction and independent checking use separate lanes in that same account.
EA-2/query accounts and original candidate custody remain intact. Partial output
is destroyed on error; spent work remains charged.

Private V1 component identities frame the absent-bound profile, complete local
V3 SCC record, member EA-2 local records, resolved row summaries and exact target /
equation entries, plus the conservative may-failure indexes. External calls bind
the completed callee component; internal calls bind its local member. Runtime
array ranks never become local identity coordinates. Recursive fingerprint hints
remain paired with complete checked V3 records and owning member equations.
Global source/stage roots occur only in the final owning envelope. Independent
checking compares fresh semantics, dependencies and complete re-encoded records,
not only constructor-produced fingerprints.

The general expression census replaces any reliance on EI56's tiny local-fact
bound. Checked preflights cover nodes, depth, failure cases and exact encoded
size; composition preserves the kernel's empty/singleton shape rules. Existing
limits remain depth 256, 16,384 nodes/channel, 1 MiB summary encoding, 65,536
expressions/members and 262,144 dependency entries. No cap is raised.
Guarded arrays and source-derived leases cover retained output, clone/boxing
overlap, encoder workspace, independent reconstruction, comparison and cleanup.
The general encoder precharge includes geometric stack moves, all three final
empty-pop checks and destruction of its stack and canonical buffers. For total
expression mass m, these reserve VISIT=3m, GRAPH=m+3 and CLEANUP=m+1. They do not
reuse the seven-node EA-1 local-fact allowance.
The predecessor remains alive concurrently; these are additional logical work /
payload accounts, not physical RAM or timing measurements.

## Verification and preservation

The executable review subject is the 856-path inventory
`0944e3f9e97cc7d0a967f34ed6b600ce948f29b3e232259dec2af2739e4b2b93`.
Final documentary updates are checked separately against these tested Rust bytes.

| Check | Result |
| --- | --- |
| Default `--all-targets` | 1,649 passed, zero failed, two ignored |
| `--all-features` | 2,064 passed, including eleven doctests; zero failed, three ignored |
| Fourteen new EI57 tests | Fourteen passed, also rerun as an enumerated nonzero selection |
| EA-2 / input / shared-planner / existing structural selections | 9 / 7 / 2 / 15 passed |
| I3-A selection | 56 passed, one ignored |
| I2-P-A selection | 152 passed, one ignored |
| Production V4/EA preservation / explicit admission-boundary selection | One passed each |
| `check --all-features`, formatting and working-diff whitespace | Exit 0 |
| Semantic-authority surface and Entry interval Python controls | Seven passed in each of normal, `-O`, and `-OO` modes |
| Legacy specification manifest | Exit 1: the same 101 missing `docs/specfications/` references |
| Existing HEAD whitespace | Exit 2: retained historical disposition |

Focused selections overlap the full suites and one another; do not add them
into a unique-test total. Tests were serial and offline/locked, optimized at
level one with assertions and overflow checks enabled. Every changed executable
subject used a distinct guarded target. Retained command/executable bindings
identify the actual source and binaries, not merely the Git checkpoint.

The targeted controls include actual P -> I3-A -> EA-2 -> EA-3 continuation,
nonempty checked-negation contribution through a call chain, recursive failure
closure, real initializer roles, semantic composition order, conservative unknown,
explicit D deferral, re-encoded corruption, late rejection and spent retry
continuity. Expression and canonical limits include exact/one-over controls;
account limits include exact/one-under and arithmetic overflow. Execution and
destruction use 512 KiB test threads.

The composition-order discriminator checks explicit nonempty shared-kernel
effect expressions; the ordinary Compose source separately exercises the flat
row consumer. Maximal unknown has a direct semantic control but not an accepted
end-to-end Open-call fixture. No broader Open admission or full semantic-path
coverage is claimed.

The requested shared EA-1 preimage/postimage review preserves production error
order and canonical bytes over the fixed 27/26 tables. It does not claim identical
allocation-failure precedence for arbitrarily huge supplied slices. Source
review also moved three new limit checks before their allocations. These are
primary/worker inspections, not external implementation acceptance. A later
source check found and corrected encoder stack-work accounting before final
verification. Earlier compile-check failures and deliberately interrupted
superseded builds are retained as nonpassing attempts, not substituted evidence.

Evidence is external under
`C:\Users\gregg\.codex\visualizations\2026\09\09\01a08789-1ad8-7a33-bd8d-b930ac441eb7\ei57`,
including the exact review, concrete pre-mint contract, source inventories /
preimages, isolated build targets, command and executable bindings, selected
tests, source-review snapshots and final preservation receipt. The selected
completed matrix is `review2`; earlier attempts are not its execution evidence.
Historical manifest exit 1 and HEAD whitespace exit 2 remain nonpasses.

The real 16,384-owner whole routes and manual optimizer benchmark were not run.
No new Kani/Verus verification, physical-performance measurement or external
acceptance is claimed. Existing ignored/manual tests retain their stated scope.

## Next

Connect the existing EA-3D control semantics and EA-3E endpoint authority to this
same V5 owning chain. Keep EI53 separate; both real 16,384-owner whole routes
remain required before I3-E. Stop before I3-C finalization. No new review gate is
introduced between internal editing steps of the already selected I3-B workstream.
