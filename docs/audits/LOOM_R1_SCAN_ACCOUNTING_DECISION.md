# R1 explicit ordering scans: selected bounded policy

Status: **selected for bounded implementation by the September 11 owner
instruction** accompanying reviews `b8797c53-e025-4e75-9990-4f1185f2377f` and
`40db723f-2279-4020-90b1-6be5fc364880`. This is a narrow accounting selection,
not completion acceptance, a semantic change or a general resource-policy rewrite.
The original proposal and preimages remain in the preceding verified checkpoint.

## Exact subject and uncovered operations

Repair-entry subject at HEAD `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`
(hashes/line numbers below identify preimages, not the later repair):

- D: `src/compiler/callable_materialization/usage_linearity_handoff_v5/i2b_candidate_protocol_meet/i2b_prospective_topology.rs`, SHA-256 `03151a8a04ddaf612622d72b479982131744cb086b513a25e50cf8704b504250`.
- P: D's `i2b_prospective_topology/i2p_private_candidate.rs`, SHA-256 `cae7fc44ecd0d1562bc70b63d1f50bd4048e05ea25bd50b688f51de2215901a7`.

In `validate_c4_core_family_census_observed` (D:8798; comparison at 8819),
`family.records.windows(2)` compares complete canonical `Vec<u8>` records with
`>=`. A successful invocation compares `sum(max(family.records.len()-1,0))`
pairs across 19 families. The first non-increasing pair terminates validation.
This is a separate scan, not a standard-library sort comparator.

In `independently_validate_retained_scc_identity_observed` (D:8855; comparison
at 8872), adjacent SCC record identities compare their canonical buffers with
`>=`. It visits at most `max(scc.records.len()-1,0)` pairs, stopping at the first
non-increasing pair. Graph-identity mismatch short-circuits before entering it.
The preceding structural-equality precharge covers that graph comparison only.

**September 12 descriptive correction:** the earlier five-family/two-SCC
invocation count omitted native replay and the complete second derivation.
On the successful current private prepare path the count is **eleven family
scans and three SCC scans**, by caller analysis. The accepted selected rule
below already charges every reached invocation; no missing runtime charge or
accounting-policy change follows from this documentary correction. Original
review packages remain unchanged.

For source inventory `4bc504f4c198b6f7ef4979f4b116d390186aa842d5c93305be590146db9af465`
(current line numbers, unlike the repair-entry preimages above):

| Call composition | Family scans | SCC scans |
|---|---:|---:|
| D `independently_validate_native_i2b_d_observed`: direct census (11994), core derivation (12019 → 9184), native replay (12070 → 12834 → 9184), SCC validation (11950) | 3 | 1 |
| D `derive_with_order_observed` (12985): native derivation plus independent validation | 4 | 1 |
| D `independently_reconstruct_private_prospective_topology_observed` (13091): independent validation plus full `derive_with_order_observed` replay (13178) | 7 | 2 |
| P prepare: initial derivation (5329) plus source revalidation (4955) | 11 | 3 |

These are source-path invocation counts, not measured pair totals. Early
rejection may execute fewer calls/pairs; singleton families/SCC collections have
no adjacent pair. Each reached comparison charges `max(left.len(),right.len())`
afresh. No allowance silently survives across invocations.

### Bounded capacity diagnosis, not a new capacity acceptance

The retained `r1-closure-procedure-2026-09-11/final-pass/checks/live/admission-run`
receipt/log reports these accepted private fixtures:

| Fixture | Source canonical bytes | Canonical output bytes | Reconstruction work | Aggregate |
|---|---:|---:|---:|---:|
| Acyclic, 9 owners | 132,017,180 | 129,503,337 | 11,376,621 | 272,943,759 |
| Cyclic, 8 owners | 131,660,285 | 129,348,193 | 11,349,588 | 272,398,222 |

Source/output categories constitute about 95.8% of aggregate charges. These
are cumulative logical reads/writes, including copying, identity construction,
comparison and reconstruction, not unique retained bytes or RSS. The logs do
not isolate the largest encoder or comparison. Acyclic 10/cyclic 9 reject during
`SuccessfulSourceValidation` on source canonical bytes; partial counters and
the exact exhausting subcomponent are unavailable. These are observed brackets,
not universal monotone maxima or public source-program capacity.

The accepted cyclic fixture has one SCC record: its SCC scans contribute zero
adjacent-pair allowance. A cyclic premium therefore cannot be attributed to
those pair comparisons alone. The separate early predecessor reservation uses
`r + 3 * 24 * r^2 + 8` against 12,582,912; its conservative bound must not be
reported as measured peak-live records or physical memory.

Smallest next measurement: the existing two-owner acyclic/cyclic pair, with
test-local invocation/pair-allowance tallies and meter snapshots around initial
derivation and source revalidation. This is iso-owner, not edge-controlled (one
versus two calls). Current binaries expose no such decomposition, so this next
step needs a small test-only rebuild. No resource ceiling, production path,
public workload selection, or reuse optimization is changed here.

## Why current clauses do not select one answer

The [frozen contract §15](../compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md)
defines `sort_work`; the [R1 brief Step 6](USAGE_LINEARITY_CM_I2_P_A_R1_IMPLEMENTATION_REVIEW_INPUT.md)
separately names explicit `==`/`!=` comparisons. Neither unambiguously assigns
these caller-written `>=` scans. The observer's `Ordering` category describes
sorting/ordering, but passing pair counts through it currently selects the
sorting formula, not a new linear scan formula.

Earlier family/SCC `Ordering` charges authorize distinct construction sorts
(D:7638/7685 and 7396); no retained reservation declares these later scans covered.
Operation/record reservations cover other resources. Reusing any of those charges
would require an explicit lifetime/coverage rule, not merely a convenient total.

## Selected rule: per-visited-pair logical comparison allowance

Use an ordering-specific sibling to `precharge_structural_equality`, charging
`CanonicalByteRead` by `max(left_canonical_bound,right_canonical_bound)` immediately
before each visited pair comparison. These two operand shapes own complete
canonical buffers, so their lengths supply the bound without serialization.
Keep the existing `>=` result and error precedence at sufficient allowance.
This is a deterministic logical byte-pair allowance for the complete existing
comparison, not hardware loads, both operands' memory traffic, elapsed work or
exact bytes touched by a short-circuit comparator. An early mismatch does not
shrink the reached pair's charge. Empty/singleton scans add no pair charge.

The adapter maps `CanonicalByteRead(q)` directly to `SourceCanonicalBytes(q)`
and once to aggregate work. Never send q through `Ordering`, whose argument is
a raw collection length expanded through `sort_work` exactly once.

Family operands are complete `Vec<u8>` payloads. SCC operands are complete
`StableCanonicalCallableSccRecordIdentityV5` objects: derived ordering compares
their `Box<[u8]>` payload (including prefix/length discrimination), then the fixed
`StableDigestV1([u64; 4])` lanes if payloads tie. Preserve `left.identity >=
right.identity`; do not substitute payload-only ordering. The complete logical
comparison allowance includes this fixed scalar bookkeeping under the existing
nonphysical operation-accounting convention. Digest lanes and length metadata
are not additional owned canonical buffers; no extra physical-byte or per-lane
charge is introduced. Malformed identities still use the original comparator;
active upstream identity validation is not permission to alter that expression.

Record the rule in the active R1 policy and observer contract, leaving
the frozen sorting formula specific to sorting. Each charge covers exactly one
immediately following explicit comparison. A repeated invocation charges afresh;
early exit charges only visited pairs, including the detecting pair. No unused
scan-wide balance is retained, refunded or reused. Checked category/aggregate
exhaustion must prevent comparator entry and map to the existing resource error.

Unselected alternative: a scan-level logical reservation and its resource mapping,
including whether `scan_work(n)=max(n-1,0)`, coverage lifetime and early-exit rule.
It is a legitimate different policy, but is not supplied by `sort_work`.
Do not choose either rule to preserve historical 9/8 admission measurements.

## Verification after selection

Observe comparator entry separately from the charging helper. For both sites,
exercise zero/one-record scans, successful traversal, first and later bad pairs,
exact allowance and one-unit-short rejection, fresh repeated invocations, category
and aggregate exhaustion, maximum operand bounds and checked counter arithmetic.
Read existing lengths directly; computing q uses max, not an unchecked sum or
an unaccounted canonical re-encoding.
For SCCs, verify that graph mismatch skips the scan. For family census, preserve
the earlier tag/census rejection. Assert semantic results with sufficient budget,
denial before the intended comparator and no unrelated rejection masking a test.

Failed meter authorization is atomic at `I2paMeterV1::charge`: category and
aggregate successors are checked before either is published. Rejection does not
reach the independent census. The observer remembers the first failure; retry
through the same observer (including a clone or zero allowance) does not invoke
the callback or resume comparison. It remains an interruption, with the original
resource error taking precedence over semantic failure.

Do not generalize this to transaction-wide rollback. The existing callback
updates the meter before its independent census, whose artificial inconsistent
state can fail after a category write. Coherent active state and bounded meter
admission prevent that earlier census overflow; tests should preserve, not repair
or hide, the existing behavior under deliberately divergent test-only state.

Then remeasure admission and run the full owning Rust matrix after the final
repair. Keep prior receipts as historical evidence, not current completion.
Reconcile the full accumulated R1 findings ledger and obtain exact source-bound
completion acceptance before R1-CLOSE. No resource ceilings, stable identities,
production stopping point, V4/V5 cutover or Q2 status changes are selected here.
