# Finite reference probes for checked summaries and constructive representations

These unchanged reviewer-supplied Python programs explore sequential checked
addition on a finite integer carrier. They are documentary research experiments,
not compiler tests or conformance requirements. The
[companion](../recovery-to-target-design.md) states their mathematical scope.

Use Python 3.11 or newer, without `-O`; both programs use assertions. Choose an
output path outside the source repository:

```text
python -B checked_translation_summaries.py --output PATH_OUTSIDE_REPO/results.json
python -B CORE9_canonical_checked_translation_probe.py
```

The first source's SHA-256 is
`879588848de9c17a81bed2ff28711c6d162fbfde9993201f0f36304f89bfbece`;
the second's is
`6608c38a15a65b6c9915231cd9372797d0c65a7cc9e25cd8473f1e50d2a15b31`.
The CORE9 package records fresh Python 3.12.14 runs and preserves the original
reported first-program result separately. Runtime-version differences remain
visible. Exact result bytes and logs belong to that external package.

The prefix program checks 3,906 blocks, 31,248 direct evaluations, 22,461 split
compositions, 29,791 short-block associativity triples and 21,216 repeated
evaluations over 2,652 repetition cases. The canonical program independently
finds 205 reachable functions and 205 interval summaries on `[-4,3]`, then checks
42,025 ordered compositions, 336,200 pointwise composition evaluations,
8,615,125 associativity triples and 41,000 repeated evaluations for counts
0 through 24. Both expose a failure-position distinction forgotten by their
coarse outcome summaries.

Finite checks do not prove every carrier's theorem, validate arbitrary machine
arithmetic, execute Loom source, preserve arbitrary effects or establish a
runtime speedup. A proposed source-tree refinement for locating first failure
is not implemented by these probes.

## CORE9-R1 constructive controls

The second review supplied five experiments in one unchanged script,
[`constructive_controls.py`](constructive_controls.py), SHA-256
`0d65396aa9c1c2bad655cd680fc10cc8b858c22d195facc22b9721f3515c67b8`.
Run `python -B constructive_controls.py` with Python 3.10+ and assertions enabled.
The CORE9-R1 Python 3.12.14 rerun matches the supplied parsed result exactly:

- Sorted annotations: 364 sequences, 2,005 splits, 57 distinct annotations,
  185,193 associativity triples, seven range queries; one 1,024-element
  persistent update creates 11 nodes and preserves the old snapshot.
- Boundary connectivity: equal degrees/cost give two four-vertex cycles versus
  one eight-vertex cycle.
- Pseudometric quotient: 195 duplicated rectilinear point instances, 11,674
  source tours and 350 lifts; quotient sizes one through four, plus an optimal
  original witness not obtainable by consecutive-class expansion.
- Certified enclosures: 256 finite integer completions illustrate pointwise
  dominance; these are not empirical timing intervals.
- Learned abstraction: all state pairs checked on eight states; increment-only
  gives two parity classes, adding halving gives eight classes.

[`continuation_and_witness_controls.py`](continuation_and_witness_controls.py)
is a separate CORE9-R1 supplement, not an edited reviewer program. Run it with
the same command form. It checks 59,040 summary/continuation point combinations
(205 summaries, 36 nonempty target intervals, eight inputs), the success,
precondition-failure and overflow examples, strict dominance across 25 surrounding
cost tables, an explicitly non-strict tied/canonical witness control, both a
sortedness-preserving and a breaking update, and a nested certified enclosure
refinement. Its three illustrative requests do not share contradictory costs.

Fresh results and exact source/input bindings belong in the external CORE9-R1
package. All counts are finite mathematical checks: no Loom example execution,
formal proof checking, compiler conformance, performance benchmark or adopted
new capability follows. The earlier CORE9 results above remain historical
receipts for unchanged original sources, not new runs in CORE9-R1.
