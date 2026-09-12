# Complete index-builder attribution — September 12

The original index measurement below remains bound to its original subject.
The later [complete core measurement](#complete-core-identity-measurement)
extends attribution without changing charges or granting capacity acceptance.

Status: bounded default-profile diagnostic evidence, not capacity acceptance,
optimization, CM completion or production V5 authority. Accepted R1-CLOSE and
W1-SIG decisions remain unchanged.

## Measured boundary and attribution

Test-only spans enclose the complete `derive_retained_indexes_observed` builder:
scratch semantic lookup, all eleven kinds' argument formation, ordering and
duplicate checks, header/entry encoding, retained payload copy and identity mint.
Formation includes argument evaluation before insertion. Shared overhead remains
separate from per-kind work. Expected-versus-stored validation outside this
builder is not relabeled as index construction.

Each successful real prepare has three builders during initial D derivation
(forward, reverse replay, expected reconstruction) and five during source
revalidation (three reverse replays, two expected reconstructions). These are
eight builder invocations, not the eleven family scans. Blocked construction has
its own role. Failed builders report observed partial work and incomplete exits.

The six additive observer counters are source records, source bytes, output
bytes, ordering, reconstruction and aggregate work. Child intervals are disjoint;
their sum plus parent self-work equals the inclusive builder interval. Builders
plus the explicitly unattributed remainder equal each enclosing phase. Peak live
state and the full sixteen-counter readiness vector are reported separately,
not added as interval deltas.

## Results

All five selected fixtures prepared successfully under the existing defaults.
This establishes their measured admission only, not a universal capacity pass.

| Fixture | Revalidation source bytes | Complete indexes within those bytes | Share | Kind-8 value bytes per complete builder | Repeated member bytes |
|---|---:|---:|---:|---:|---:|
| Two-owner chain | 11,487,396 | 617,755 | 5.3777% | 719 | 250 |
| Two-owner cycle | 22,096,543 | 1,194,405 | 5.4054% | 1,434 | 500 |
| Four-owner cycle | 44,705,137 | 2,424,475 | 5.4233% | 5,484 | 2,000 |
| Two disjoint two-owner cycles | 44,612,594 | 2,385,235 | 5.3466% | 2,868 | 1,000 |
| Normal-source scalar | 1,965,099 | 77,690 | 3.9535% | 800 | 729 |

The matched four-owner fixtures preserve definition names/order, protocol,
occurrence and relation counts, eight graph nodes, and one incoming/outgoing
edge per owner. SCC sizes are `[4]` versus `[2,2]`; member identity lengths are
independently asserted equal. The kind-8 operand census agrees with
`sum(SCC member count * complete SCC identity length)`. Its repeated-member
component is exactly 2:1; total index or prepare work is not.

The four-cycle and split-cycle complete prepare aggregate counters are
135,333,507 and 135,053,190. Source bytes are 65,163,125 and 65,031,829; output
bytes are 64,492,645 and 64,355,918. Full vectors remain in raw receipts.
The scalar is one actual file/link/sign/private-prepare attempt, not a fixture
authority constructor or a multi-attempt round-trip helper. Its aggregate is
6,005,412; source/output bytes are 3,039,252 / 2,726,042. Loading and signing are
outside the measured private-prepare interval. Preparation and commit preserve
the source; they do not change production phase entry.

## Failure and transparency controls

Tracing off/on produces the same exact failure and all terminal readiness
counters for family/SCC source and aggregate denials. Terminal capture retains a
value-only counter snapshot, not a strong reference to the meter/observer. It
applies after meter creation, not to failures before that point.

A compound append accepts its source-read authorization, fails its output-write
authorization and leaves the destination unchanged. Accepted work remains
charged; retry in terminal failure adds nothing. An earlier real D kind-8 denial
also leaves output counters unchanged while preserving accepted source work;
its child and enclosing spans unwind as incomplete. These are selected failure
controls, not an exhaustive claim about every clone helper or rejection.

Tracing is logically/accounting transparent for the tested cases. Test-only
span bookkeeping still exists when detailed tracing is off: this is not a
zero-overhead, timing or physical-memory benchmark. Instrumenting all eleven
kinds in source does not mean every fixture nontrivially exercises every kind.

## Evidence and remaining work

External `idx0912/checks/build-r3` retains raw commands/results, the exact binary,
changed postimages and source manifest. Manifest SHA-256:
`21111ef655ff6efaa76ca58e1c568dec95dbca3c69474c1e49582fe99c163584`;
source inventory `bae81ee6ca0a16b078c245e053b8cc91c335ebee786e3e615d326ba45d4d9267`;
binary `4a027008433ad0e82a85d58dbac8b7a5e528106c219089e3904488a11e927668`.
Default `cargo check --tests` and library test build passed; 49 selected `i2pa_`
tests passed, one manual probe ignored. The four diagnostic tests are included
in 49, not additional. Two exact EA continuity consumers also passed under a
separate source/binary-bound receipt. Earlier failed compile and r2 evidence
remain historical; r3 counters match r2 successful-case counters exactly.

`reconciled.json` independently checks emitted interval sums, roles and kind-8
identities: forty complete builders across five fixtures, plus one incomplete
early-denial builder. Full default/all-feature matrices remain deferred by the
owner, not waived. Subsequent CM changes require their own execution/applicability
binding; these r3 receipts are never relabeled as a build of later bytes.

Indexes explain only a small part of absolute revalidation source traffic, but
42.4019% of the matched four-owner source-byte difference: 39,240 / 92,543. That
whole-phase difference is only 0.2074% of the split-cycle baseline. Absolute share
and contribution to a controlled difference answer different questions; neither
alone selects an optimization or supports extrapolation.

## Complete core-identity measurement

The subsequent `byte0912/checks/build-r1` adds test-only spans around the complete
`derive_core_identity_observed` call, beginning before its entry Operation.
Disjoint children measure family construction, census, encoding and identity
mint, including collision handling. Standalone calls are classified; selected
prepares exercise forward/reverse/expected-reconstruction counts `[1,1,1]` in
D derivation and `[0,3,2]` in revalidation. There are forty completed builders
across five successful fixtures, plus one incomplete encoding-denial builder.

External family construction, census, expected-versus-stored core equality and
witness-family construction are separate roots. They occur once each in initial
derivation and twice each in revalidation. They are not relabeled as core-builder
cost. Successful builder self-work is its one entry Operation. Existing index
spans and formats remain separate. The six additive vectors reconcile children
plus self, and core plus indexes plus external work plus remainder, against each
phase and whole prepare. Full readiness and peak state remain separate.

| Fixture | Revalidation source bytes | Complete core | Core share | External core-related work | Indexes | Remainder |
|---|---:|---:|---:|---:|---:|---:|
| Two-owner chain | 11,487,396 | 2,093,515 | 18.2245% | 837,014 | 617,755 | 7,939,112 |
| Two-owner cycle | 22,096,543 | 4,399,690 | 19.9112% | 1,759,346 | 1,194,405 | 14,743,102 |
| Four-owner cycle | 44,705,137 | 9,173,130 | 20.5192% | 3,668,366 | 2,424,475 | 29,439,166 |
| Two disjoint two-owner cycles | 44,612,594 | 9,178,430 | 20.5736% | 3,670,486 | 2,385,235 | 29,378,443 |
| Normal-source scalar | 1,965,106 | 211,800 | 10.7780% | 84,506 | 77,690 | 1,591,110 |

Core construction is a larger contributor than indexes, but it does not dominate
the whole phase. In the matched four-owner revalidation difference, core source
bytes **decrease by 5,300** and external core-related bytes by 2,120. Indexes add
39,240 and remainder adds 60,723, giving the observed total increase of 92,543.
For aggregate work, the corresponding signed components are −7,140, −2,540,
104,635 and 80,299, totaling 175,254. All six signed differences and whole-prepare
vectors are retained; no nested interval is counted twice.

The new encoding-denial control reaches the first forward encoder after both
family and census children complete. The encoder's Operation and RecordVisit
add `[1,0,0,0,1,2]` before its first one-byte tag is denied. The complete terminal
vector, error, stage and preserved source agree with tracing off/on; child/root
exit incomplete and mint is not reached. The test is
`i2pa_capacity_core_encoding_denial_preserves_failure_and_terminal_counters`.
Existing selected denial/copy/ownership controls remain in the same run.

The combined default test binary is
`c94edd5e94fab1da729ffffe851e191b71e6385bb0e741cd515607ff431262f5`,
source inventory `5a0366b78ca4a5a52600e2e73f708e015731228de72b84c61f87636135d44346`.
Default check/test build passed; **50 I2PA tests passed and one manual probe was
ignored**, including all five capacity tests. The same executable passed 89
direct CM, five exact EA/production and seven owning-origin tests. These are
151 total passes, not an additional capacity acceptance or full matrix.

Independent `core-reconciliation.json` validates 41 builders, 163 children, 60
external intervals, eleven phases and all printed additive sums/roles/differences.
It also matches 1,726 prior diagnostic records for unchanged synthetic inputs.
The scalar uses the actual compile-time mirror path in its source anchor;
`member0912/source` and `byte0912/source` are different canonical inputs. Its
current full aggregate/source/output values are 6,005,433 / 3,039,261 / 2,726,052.
Current scalar arithmetic is reconciled internally; cross-build counter equality
is not asserted. Prior scalar numbers retain their original subject binding.

The command wrapper exited nonzero after all successful tests while retaining
one overlong Windows postimage path. `retention-repair.json` records verified
extended-path copying of all four changed Rust files; no tests were rerun or
failed results rewritten. The exact binary, raw results and source remain bound.
Later documentary changes are listed separately by the final receipt.

The remaining unattributed traffic is now the next measurement candidate, not
permission to optimize a guessed hotspot. No digest substitution, cache reuse,
weakened reconstruction, raised limit, physical representation change or timing/
peak-memory claim follows. Internal migration still needs its selected capacity
envelope; public/cold workloads remain separately selected. Full matrices are
deferred, not waived, and V5 production entry remains closed.
