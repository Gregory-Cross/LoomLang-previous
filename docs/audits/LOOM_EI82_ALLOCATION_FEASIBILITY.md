# EI82 — local reservation feasibility and later C stop

Status: **paper candidate rejected as a complete forward-call repair**, September
30, 2026. No Rust, native build, test, quota or identity-format change. EI81's
candidate-specific negative is accepted on inventory
`880ceb3b7b87848f4aae14f184be4bf57e8e2680b9bdd4718368d39ffe36653d`;
EI80 remains blocked and unaccepted. This new account is submitted evidence,
not independent source-review acceptance.

The owner requested a finite allocation-only account before deciding whether to
implement and rebaseline. The entry source is the accepted EI81 inventory above;
its Rust is still EI80's current nested-Eval implementation. EI81's proposed
compact-call grammar is not combined with this candidate. All limits, source
subjects, full comparisons and success assertions remain unchanged.

## Result and decisive remaining consumer

Pre-sizing the two selected builders reduces the inferred complete inherited A
requirement from **171,387,155 to 123,976,934**, including initial cleanup and
metered sizing. Its 134,217,728 allowance would have **10,240,794** headroom.
That is a conditional result for one inherited allowance, not completed capacity.

Later, EA-4-C's independent publication window has a separate **8,388,608** limit.
The unchanged final-program grammar contains the full source binding S directly,
then the complete manifest containing S and the endpoint identity F. On this
source, `S=1,438,166` and `F=1,572,785`. Its independent full-byte comparison alone
therefore requires:

```text
program bytes >= S + (S + F) = 4,449,117
comparison work >= 2 * (2S + F) = 8,898,234
minimum excess over C independent cap = 509,626
```

This omits every other field, binding, domain, frame, read, sizing walk, ordering
operation and readiness check. All omitted work is nonnegative. It is a lower
bound, not C's exact total or a prediction of the first native refusal. Another
earlier limit may refuse first. Reserving differently cannot reduce these bytes
or this unchanged comparison schedule. Even exact allocation of every buffer
would not remove this particular lower bound.

Source chain (paths below abbreviated to the prospective-topology directory):

- `i3c_publication.rs::View::source` returns retained `source_binding.bytes`.
- `ManifestView::authority` includes S at index 0 and F at index 2.
- `FreshProgramView::authority` includes S at index 0; `emit_evidence` freshly
  encodes that same complete manifest through the sink.
- `effect_resolution/publication_rules.rs::encode_program` emits every authority
  and the evidence; `encode_manifest` emits every manifest authority.
- `independent_program` sends the fresh program through `CompareSink`.
  `CompareSink::raw` calls `Scope::equal` on both complete byte slices.
- `i3a_meter.rs::Scope::compare/equal` charges their summed lengths. The active
  publication window accumulates those charges in its independent lane.
- `finalize_checked`'s final `run_window` uses C's own
  `IndependentReconstructionWork`; `publication_rules::Budgets::default` sets
  that limit to 8,388,608. Earlier inherited A savings do not enlarge it.

The finite negative stop is consequently reached on paper. No implementation
or native probe is justified as the complete repair on this account. It does not
reject the local optimization's usefulness as part of a separately complete
successor, or imply that limits should rise or validation should be skipped.

## Two local reservations and their complete debit

The endpoint reservation is bounded, not an exact semantic sizing pass. After
the existing `definition_order` completes, compute with checked scalar arithmetic:

```text
QF = 2 * (domain.len + u16 version width + u64 child-frame width + R)
   = 2 * (42 + 2 + 8 + 1,553,598) = 3,107,300
```

The complete F length is 1,572,785, leaving 1,534,515 bytes of charged slack.
Other sources that exceed QF must still use ordinary fully metered growth.
An exact endpoint length would require another accounted variable-field walk,
including temporary value encodings; it is not credited as a free alternative.

The A transaction has four already retained children. Its exact length is:

```text
QA = 48 + 2 + 4*8 + S + F + registry + inventory
   = 48 + 2 + 32 + 1,438,166 + 1,572,785 + 79 + 1,250
   = 3,012,362
```

Use a local opt-in constructor retaining the existing emission and hash logic.
Do not change global `Owned`, ordinary `records::identity` callers or C's encoder,
which already sizes then reserves its outputs. Preserve the actual `u16(1)`
version emission even though the endpoint domain's spelling includes V2.

Before reading lengths or calculating either capacity, the proposed x64 sizing
reservation is atomic:

| Builder | READ | LOOKUP | Total preparation |
|---|---:|---:|---:|
| Endpoint | 2 * sizeof(usize) = 16 | 4 checked scalar decisions | 20 |
| Transaction | 5 * sizeof(usize) = 40 | 9 checked scalar decisions | 49 |

These are stack calculations: no new semantic walk, owning scratch, VISIT,
WRITE, GRAPH or live allocation. This is the proposed metering contract, not
executed code. Each subsequent `Owned::with_capacity` additionally reserves
**one CLEANUP unit and the full logical capacity** through existing `grow(false)`.
Neither cleanup nor preparation is erased from the account.

Canonical appends still charge their complete READ/WRITE amounts. Hashing still
reads domain plus bytes. Every independent derivation and full comparison stays.
Capacity is neither emitted nor hashed, so this local schedule can preserve
domains, bytes and digests. Any future work receipts must use changed expenditure;
historical readiness values cannot be forged to preserve their old identities.

## Exact selected-work changes

For append length n, current growth replaces capacity c with `max(2c,L+n)` when
needed, charging relocation READ=L, WRITE=L and CLEANUP=1. Endpoint prefix
`[42,2,8,R,8]` reaches capacity QF; all later prefixes fit. Transaction's complete
sequence is `[48,2,8,S,8,F,8,79,8,1250]`.

| Per encoding | Old relocation READ = WRITE | Old cleanup | New cleanup | Net work reduction including prep |
|---|---:|---:|---:|---:|
| Endpoint | 1,553,744 | 4 | 1 | 3,107,471 |
| Transaction | 2,876,562 | 5 | 1 | 5,753,079 |

The per-resource deltas, in order READ, WRITE, COMPARE, VISIT, LOOKUP, GRAPH,
CLEANUP, are:

```text
endpoint:    [-1,553,728, -1,553,744, 0, 0, +4, 0, -3]
transaction: [-2,876,522, -2,876,562, 0, 0, +9, 0, -4]
```

Inherited A contains six endpoint and five transaction encodings: A independent
construction 2/1, B entry 2/2, C's A validation 2/2. Growth-only savings with the
eleven initial cleanups retained give 123,976,569; the proposed preparation adds
`6*20+5*49=365`, yielding 123,976,934. The owner's 123,976,558 estimate had omitted
those eleven cleanup units as well as preparation.

| Window/counter | Existing observed or inferred value | Conditional candidate value |
|---|---:|---:|
| A total work | 58,127,780 | 40,406,680 |
| A independent subtotal, included in A total | 43,252,329 | 31,284,308 |
| B total work, includes entry | 67,991,339 | 50,270,239 |
| B entry inherited A work | 64,067,413 | 46,346,313 |
| B own independent reconstruction | 2,253,611 | 2,253,611 |
| C complete A entry, inferred from identical `validate_a` | 64,067,413 | 46,346,313 |
| C B entry, same fresh projection/completion | 2,253,611 | 2,253,611 |
| C entry total before own publication | 66,321,024 | 48,599,924 |
| A + B + complete C-entry prefix | 192,440,143 | 139,276,843 |

The old failed C prefix of 25,313,908 is not a completed C entry. Do not subtract
the full savings from that partial observation. C's B entry does not call the
selected encoders; fresh projection, source comparison, completion and complete
comparison retain their work. The final whole-EA-4 total remains A+B+C, with no
double addition of entry or independent subtotals.

Changed observations include resolution Scope READ/WRITE/LOOKUP/CLEANUP,
combined work and live/peak, active A/B/C window totals, retained retry budgets
and final readiness work/whole-work fields if a route could complete. Population
counters and encoded byte lengths remain fixed. P/D and separate I3-A/input-query/
preparation meters are unchanged. C's own canonical byte/population quotas and
its own reconstruction schedule remain unchanged. No completed C readiness or
comparison total is claimed: the later C bound already rejects this candidate.

Through both C entry validations, the shared authoritative lane changes one
endpoint and one transaction encoding, and the independent lane changes seven
endpoint and five transaction encodings. Two endpoint encodings precede A's
window. Whole-EA-4 therefore changes six endpoint and six transaction encodings;
inherited A changes six and five. These are distinct accounting populations.
B's inherited reconstruction would consume 4,507,222 of 8,388,608. The whole-EA-4
prefix leaves 129,158,613 of 268,435,456 before C's own work; neither surplus may
be transferred to C's independent limit.

The eventual operational comparison creates a separate meter: SourceBytes
134,217,728; Records 8,388,608; Lookups 8,388,608; ComparedBytes 268,435,456;
aggregate 536,870,912. Membership comparison, correspondence construction,
both projections and full comparison remain required. Their complete consumption
is uninstantiated here, because this candidate cannot supply the finalized V5
owner. An unchanged comparison representation is not proof its quotas pass.

## Storage horizons and recovery

Endpoint `definition_order` precedes allocation. Five definition indices use a
64-byte logical order capacity on x64 and a 96-byte growth overlap. Keeping this
order avoids overlapping the new large buffer with ordering construction.
The old endpoint output reaches the same 3,107,300 capacity before any subsequent
heap-producing operation; its largest output growth overlap is 4,660,950.
Later `row.value.encode` leases/raw Vec/Owned temporaries remain fully charged
and overlap the same final output capacity in both schedules.

Transaction output holds four borrowed children throughout. Old retained
capacity 5,752,896 and growth overlap 8,629,344 become capacity 3,012,362:
**2,740,534 fewer retained bytes per transaction buffer**. Its early reservation
does not overlap a new intermediate allocation.

| Horizon | Required residents and consequence |
|---|---|
| P through EA resolution | Source candidate, original topology, source binding, records and envelopes remain owned; no selected change occurs yet |
| Endpoint refinement | Resolved owner, actual and expected overlays, actual and expected endpoint outputs coexist; expected products drop after comparison |
| A entry | Stored endpoint remains; retained-content temporary is dropped before independent overlay/encoding |
| A construction | Actual/expected cores and transaction outputs coexist; expected products drop before returning A |
| B entry | Stored transaction plus **two** temporary transaction identities coexist alongside expected core: three transaction buffers, not two |
| C entry | The same three-transaction window also retains B projection/completion |
| C publication | Fresh B products coexist with C manifest/bindings/order/program; C already exact-reserves outputs and streams independent comparison |
| Full comparison | Both finalized owners, bridge, harness snapshots and both projections coexist; selected encoders are not called again |

For successful local builders on this fixture, the selected reservations do not
increase local peaks under that placement. This is not a measurement of a new
completed route. Holding other allocation shapes fixed, historical returned-B
resolution live storage 12,500,636 becomes 9,760,102. The observed failed-route
peak 26,454,078 does not establish later C or comparison peaks. I3-A, input-query
and preparation use separate retained scopes; resolution's 268,435,456 live cap
is not process-wide memory. Later-route and process peaks remain UNKNOWN.

Sizing refusal commits no denied debit; overflow after authorized sizing keeps
that expenditure. Allocation refusal preserves earlier order/sizing charges.
Later failures release temporary live reservations while retaining cumulative
work and peak. Immediate predecessor custody and A/B/C stored retry budgets must
remain. No fallback allocation after refusal, counter reset, clamping, use of
allocator excess, or refund is allowed.

## Disposition, verification and possible continuation

The unchanged limits and finite stop exclude these two reservations as the
complete EI80 regression repair. Keep the useful local optimization contract,
but do not implement/rebaseline it on a purported positive account. A next
complete candidate must also address repeated full authority in C's program and
manifest, with independent validation and all costs retained. Changed formats
or validation contracts require their own concrete owner decision. The present
result does not select such a redesign or a saturated-call shortcut. Preserve
argument/invocation interleaving and observable intermediate residual failures.

If the local reservation is later selected within a complete successor, focused
controls must cover full old/new bytes/domains/digests; each sizing overflow and
exact/one-short READ/LOOKUP/live/CLEANUP boundary; oversized endpoint suffix
growth; later copy/hash/comparison refusal; predecessor recovery and persistent
retry expenditure. Rebaseline operation-specific controls from independent
operands, including the EA-4-A encoding/copy boundary. Preserve EI80's five actual
subjects, live-residual failure control and the genuine forward-call success
assertion. These are future requirements, not tests run here.

The external `account.py` reproduces exact growth, preparation, wrapper deltas
and the decisive C lower bound under normal Python, `-O`, and `-OO`. The review
package binds source excerpts, original native operands, full source inventories
and documentary patch round trips. Those checks do not execute Rust or confer
independent review. Cargo builds/tests, broad suites and new native memory
measurements are NOT RUN. Historical nonpasses remain historical.

EI81 Delivery R1 fixes only canonical JSON replay comparison across LF/CRLF;
exact archive hashes and duplicate-key rejection remain enforced. The original
archive is preserved, and the corrected nested delivery verifies under normal,
`-O`, and `-OO`, with explicit newline, changed-number, array-order and duplicate-
key controls. Its source and native results remain the original EI81 subject.

The authority context still reports the pre-existing stale D contract pin;
P is CURRENT and the edit verification plan passes. No authority pin was changed
or stale result relabeled. HEAD, branch, real index, Cargo.lock and all Rust are
preserved. B12 and existing peer dispatch continue under their own boundaries;
EI53, both real large routes, completed capacity, I3-E, UsageLinearity, commit,
push, freeze and public publication remain separate.

## Source-review acceptance and EI83 continuation

The supplied second review accepts this bounded allocation-only rejection on
final inventory `6753928de963ac7b2ba8cc84ced4035ba2d19e3fd66c58b7aa95087e8c9c1d30`.
Its source-review checkpoint is closed; this does not accept EI80 or implement
the rejected candidate. Original source, logs and archives remain preserved.

The owner continued the [EI83 paper account](LOOM_EI83_SOURCE_BINDING_FEASIBILITY.md).
It compares upstream S deduplication, C's top-level S removal and the two local
reservations. S-only fits inherited A and both C constraints under the recorded
bounds. Final operational-comparison and absolute storage accounting remain
unresolved. No private-format revision or Rust implementation is selected here.
