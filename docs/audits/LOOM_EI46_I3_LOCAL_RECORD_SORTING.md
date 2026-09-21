# EI46: selected two-consumer I3 local-record sorting

September 17, 2026. **Accepted at the submitted two-consumer sorting scope**
by the supplied EI46/EI47 reviews, on source inventory
`6591c57044e99bed900a01c7ef777681db28f4faeb42ca1dca10588f420b4159`
and archive SHA-256
`b44c312fa129742fe50483280d84aae18ea0bd1b44577195719ab356c76299a3`.
The chain-helper sorting hold closes. Real large P/I3 lifecycle and I3-B remain
held; this acceptance neither transfers to later source nor changes limits.
The supplied EI45 reviews selected the demonstrated
sorting candidate and separately authorize a coherent P preparatory refactor.
They did not inspect or accept EI45's scratch patch/native receipts. This record
does not transfer EI44 acceptance to the changed source.

## Exact implementation scope

`i3a_records::build_with_checkpoint` sorts its authoritative local records with
the new private `i3a_meter::record_sort`. `i3a_check::verify` applies the same
primitive to its own independently generated expected records. These are its
only non-test consumers. Other heapsorts, SCC algorithms, comparator semantics,
canonical grammar, collision checking and all numeric limits remain unchanged.

The bottom-up merge sorts scalar indexes into immutable record positions using
two guarded `Owned<usize>` arrays. The inverse permutation then swaps **whole
records**, including group/member fields and owned identity buffers. It neither
clones canonical buffers nor exposes intermediate indexes as canonical ranks.
Collision indexes are still constructed after final placement. Independent
checking does not borrow the authoritative order as its expected answer.

The algorithm maintains these relationships:

1. Each initialized merge order is a permutation of `0..n`; each pass writes
   every destination once by merging disjoint runs and preserves that multiset.
2. Inversion sets `scratch[order[destination]] = destination` exactly once for
   each source slot. Each subsequent paired record/index swap moves a whole
   record toward its destination while preserving the remaining permutation.
3. Comparator denial aborts before its comparison; later step denial can leave
   a partial unpublished permutation. All records remain owned exactly once;
   common adapter failure returns the unchanged complete committed candidate.

Equal-key relative order is not a new guarantee. Successful canonical-record
consumers retain their duplicate/independent-equality obligations. The tagged
control requires bijection and field association, not stability between ties.

## Operation/storage account

The existing `Scope::compare` reserves both complete operand lengths before the
unchanged lexicographic comparison. Index initialization uses guarded pushes;
index/record inspections use lookup charges; installations, buffer swaps and
permutation updates use graph charges; whole-record moves reserve visits.
Arithmetic for merge widths/endpoints remains checked.

Both arrays use `Owned`'s pre-allocation live-capacity and cleanup reservation.
Their simultaneous payload is `2*n*size_of::<usize>()`, or 262,144 bytes at
16,384 on this target. The existing records and their nested buffers remain
live throughout. Reusing the second array for inversion adds no third array.
Drop releases live bytes but never accumulated work; denied charges preserve
prior successful reservations. No unmetered library sort or denied-workspace
heapsort fallback is introduced.

This is a comparison/storage tradeoff, not monotone admission under arbitrary
lowered budgets. A subject that previously fit an in-place sort can legitimately
fail a lowered live-storage allowance with this implementation. No transactional
copy is needed to restore discarded scratch order on failure.

## Selected controls and evidence

The review subject includes:

- The existing 3,280 small complete-byte ordering controls, including empty,
  duplicate and unequal-length keys; exact/one-under comparison allowance and
  workspace refusal before comparator entry.
- A new tagged owning-record control: equal keys have distinct group/tag data;
  every original tag and its associated payload survives exactly once. Separate
  A/I controls deny the second permutation swap after the first has executed;
  no early drops, duplicate drops or leaked live payload are permitted.
- A real committed-candidate control that reaches the local-record sort, denies
  a permutation step, checks every retained candidate field/custody pointer and
  common zero-live failure accounting, then successfully reuses that returned
  candidate in a fresh invocation.
- Both unchanged 16,384-vertex helper recipes now require construction,
  independent checking, the exact late-order rejection and destruction on a
  512 KiB thread stack under default limits. The historical chain-denial receipt
  remains preserved; the regression no longer requires obsolete refusal.
- Existing finite real-candidate, identity/collision, independent-only denial,
  exact/one-under resource, source-restoration and P/production-firewall controls.

The owning review profile and exact results are external, not predicted here:
`C:\Users\gregg\.codex\visualizations\2026\09\09\01a08789-1ad8-7a33-bd8d-b930ac441eb7\ei46`.
Source-keyed builds retain assertions, locked/offline dependencies, selected
test names and executable hashes. Focused selections overlap the full suites;
do not add them as unique outcomes. The package's results/omissions are bound
to its final inventory, not the earlier feasibility executable.

## Separate P authorization and stop

The same supplied reviews authorize P's actual-population measurement, complete
scalable keyed correspondence and compact evaluation as a **separate subject**.
An isolated worker can develop that scope during I3 verification; no P code is
part of this review delta. Preserve weighted occurrence coverage, stored malformed
extents, bounded measurement, growth guards rather than traversal truncation,
ordered generic keys, prior-before-update history and inactive contributions.
Compact evaluation shares the diagnostic mathematics but retains neither full
names nor four history vectors; origin-bearing controls must discriminate the
fold, not only inactive direct-only large sources.

After the coherent P acquisition change, run the unchanged real large sources
to their actual next endpoints and stop before expanding into a new downstream
limit. No promise of D/P completion follows from preparatory feasibility.

The real 16,384-owner source -> P commit -> I3 lifecycle remains outstanding;
helper success cannot substitute for it. No I3-B, EA-1, public V5/UsageLinearity,
quota increase, fixture-size reduction, semantic/identity change or completed
capacity claim. Legacy manifest exit 1 and historical HEAD-whitespace exit 2
retain their separate non-pass dispositions; the manual optimizer benchmark
and any new Kani/Verus/physical-performance work remain outside this task.
