# EI76: V4 occurrence-root provenance

Status: source-review accepted on file-map
`9bf5c0a9c1ddd4ff222cfa0915f7b19b0eeae2e8e10c1435b2d85c6547a14498`.
The supplied second review and native follow-up accept the bounded production
correction. [EI77](LOOM_EI77_SOURCE_ARGUMENT_AUTHORITY_AND_INLINE_ACCOUNT.md)
corrects the textual invoking-owner and detached-pool harnesses: the original
textual test measured an initializer rather than the invoking closure, so its
length-specific coverage claim below is superseded. Original execution counts
remain historical evidence, not evidence for EI77's changed source.

The original submission follows. The owner selected this production-V4 repair
after the EI74/EI75 reconciliation and Codex/Claude work division. Codex remains
the sole repository writer; Claude's textual self-recursion acquisition diagnosis
and external readiness packet remain separate work.

## Defect and correction

The V1 definition access path begins with the framed definition identity. Where
the old classifier tested a detached-root marker, that path actually contains the
first byte of the identity's little-endian length. Lengths congruent to 2 modulo
256 therefore matched the detached prefix. This is a deterministic encoding
condition, not an estimate of exposure frequency.

`effect_endpoint.rs` now constructs a private `RootedExpressionPath` with one of
three construction-established kinds: Definition, DetachedInvocation, IterateStep.
Both access-path enumerators use these constructors. Sequence and choice children
inherit their actual root provenance; byte ordering and path framing are preserved.
Each propagation occurrence passes its kind to its exact `InvocationRelation`,
including both ordinary and recursive invocation construction. A repeated exact
expression/path with conflicting provenance is rejected.

The shared applicability classifier consumes that occurrence metadata. Its
existing structural, detached-coverage, detached-fallback and control-owned rules
remain intact. Its three consumers are explicit-bound use reconstruction in
EA-3E-C, maximal-unknown reconstruction in EA-4-A, and semantic-edge reconstruction
in EA-4-B. It no longer guesses root kind from canonical bytes or assigns a single
root kind to an expression that has several occurrences.

Production propagation independently rebuilds topology from retained source before
handoff. Full topology equality includes the new kind, expression/wrapper IDs and
target association. The private kind is deliberately absent from the historical
wire encoding: corruption controls preserve coordinates and encoded topology yet
are rejected by independent reconstruction. The lighter `validate_private` check
alone does not reconstruct this metadata; this review does not claim otherwise.

No canonical schema/version, path shortening, owner-name workaround, quota,
call-resolution rule or source-identity redesign is introduced. The V4 comparison
meter's existing `read::<InvocationRelation>()` charges `size_of` automatically;
the measured relation is 20 bytes on this native target. Stable wire bytes do not
imply unchanged native record sizes, source-read counters or work receipts.

## Verification and limits

Final native file-map identity: `68afd1487333732f694653e04ad2518fa0019abbd4d288d11030a16157ddfc6b`.
The package's final inventory adds this audit and updates the brief/roadmap after
execution. Those three documentary paths are the entire final/native difference.
Final inventory and exact patches are in the external package; Git HEAD alone
does not identify this dirty source. Seven Rust paths differ from entry.

- Four new tests supply twelve synthetic consumer cases (six lengths, with and
  without an explicit bound), six independently acquired textual cases, frozen
  wire-format checks for all three root forms, two actual distinct Iterate-step
  roots, and both one-sided and swapped-provenance rejection controls.
- Synthetic identities are minted from raw fixture names before materialization
  and their actual lengths are checked at retained authority. The textual
  `main -> relay -> forward_target` source uses lengths 257/258/259 and 513/514/515.
  Each textual case reaches actual production V4 EffectAudited finalization and
  preserves its independently materialized seven-definition census. This is
  compiler execution, not execution of the resulting Loom program.
- All three classifier consumers retain one structural observation and suppress
  the real detached coverage copy. Existing detached-only fallback tests remain
  test-only retained contexts, not a new textual-source fallback admission claim.
- 335 distinct selected tests pass across ten nonempty selections: propagation,
  applicability, EA-4-A/B/C, EI67 endpoint controls, EI69 singleton/refusal controls,
  EI71 recursive dispatch, the production authority firewall, and EI76.
- Formatting, added-line whitespace and HEAD/index/branch/Cargo.lock preservation
  are checked separately. Both broad suites are **NOT RUN**: this bounded repair
  is covered by its owning families and affected comparison controls; no feature
  routing changed. Historical manifest and HEAD-whitespace failures remain
  historical nonpasses, not newly rerun passes.

The final build used GNU 1.96.1, opt1/debug0 with assertions and overflow checks,
one Cargo invocation at eight jobs, `--timings`, locked/offline dependencies and
serial tests. It took 222.4 seconds. The monitor recorded a transient
low-commit margin, with sustained pressure warning `False`.
It measures sampled system margins, not paging, allocation failures or UI latency.

`focused-01` was interrupted at 125 seconds after an already-running Claude build
was discovered and sustained low physical memory fired. Only Codex's overlapping
process tree was stopped. `focused-02` built successfully and passed 334 controls;
the textual test reached finalization then failed an incorrect test expectation
of three retained definitions rather than seven. The corrected test derives its
census from a separately materialized owner. Both attempts remain historical;
their passes are not substituted for `focused-03`.

A generated Python cache appeared after entry and before the first build. Its
exact bytes are preserved outside source; the first two native inventories retain
it honestly. It was removed before the final build and is not a compiler delta.

## Completion boundary and next work

This selected V4 correctness checkpoint is now accepted at the inventory above.
Existing bounded acceptances retain their exact historical scopes. Claude's
`P.prepare / FrozenSourceDerivation / AcquisitionCandidate(ExtentMismatch)` diagnosis
is independent of this root classifier. Integrate any justified correction as a
separate source-bound slice after checking the returned first-check evidence.

The inline/computed-child resource account continues separately. EI75's finite
writer and selected packed-layout rejection do not authorize speculative descriptor
Rust: the positive sixteen-counter account and pre-F reservation remain required.
Genuine closed-multiple and callable-guarantee positives, EI53, both required real
large routes and completed capacity remain open. No D1-D4 adoption, missing-positive
waiver, I3-E cutover, commit, push, freeze or publication follows from these tests.
