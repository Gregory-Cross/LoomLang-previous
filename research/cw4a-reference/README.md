# CW4A reference proposal kernel — proposed outside patch

**NOT APPLIED. NATIVE TESTS NOT RUN. No pilot or benchmark is authorized.**

This dependency-free, private, standalone Rust crate is proposed for
`research/cw4a-reference/`. It does not join Loom's workspace, change its root
lockfile or compiler, implement an independent checker, or establish a real
Loom execution. The installed Rust baseline is GNU 1.96.1, edition 2024.

`Instance` admits the complete undirected packed nonnegative integer original
domain. `prepare_inequality` constructs cut coefficients and all-city membership
atoms under a supplied hypothesis. It retains duplicate and complement mass and
the all-zero signature. The current producer profile rejects atom counts outside
3..8; it does not prove an auxiliary cycle inequality or its lift.

`produce_tour` uses the immutable initial permutation, a supplied deterministic
nearest-neighbor multistart list and bounded first-improvement 2-opt.
`produce_bound` constructs the dense nonroot MST and the two cheapest distinct
root edges using signed checked integer arithmetic. It computes

```text
w(u,v) = s*c(u,v) + p(u) + p(v) - sum(ell(j)*a(j,u,v))
Z = W - 2*sum(p) + sum(ell(j)*beta(j))
proposed_corrected = Z/s
```

All these results are **unverified proposals**. Public proposal fields are
mutable diagnostic data, never authority. Independent verification of the tour,
minimum, inequality and lift is a later checker task with separate authorship.

`prepare_arm` gives all three modes the same immutable inputs, tour engine,
optional conventional strengthening, potential engine, frozen schedules,
capacity parameters and outer kernel ceilings. It uses a fixed conventional
integer subgradient schedule starting from zero. `StaticSkip` can spend the
saved acquisition budget on the same conventional continuation. `AcquireMask`
prepares the identical optional population as `AcquireUse`, but passes no
optional coefficients, beta, resulting tree or degrees into continuation.
Administrative progress and depleted budgets remain visible. The use mode
constructs further proposals under the supplied hypotheses; it does not put
those values into a checked receiver. No mode tunes triggers or selects bundles.

The static policy is substantive and exposes the same available engines; its
competence is **not qualified** by these calibration constants. Independent
development qualification, strongest-applicable conventional baseline selection,
freezing and complete receipts are required before comparative evaluation.
This crate supplies the W2-08 control modes; it does not replace CW5's principal
learning arms, decision opportunities or all-in-cost protocol.

`checked_result()` always returns the explicit hold set. There is no accepting
REFERENCE_CONTROL interface today. This crate cannot mint a receipt, assert
certificate validity, publish checked U/L, prune, fabricate a Loom ticket or
pending image, waive source authority, or report an acquisition benefit.

`Meter` records a kernel-operation proxy, cumulative requested vector payload
and proposal count, with each charge before its operation. Earlier expenditure
and proposals survive a suffix refusal. Allocation requests remain charged on
later copy refusal or drop; this is not a peak-memory measurement. Input storage,
stack/metadata/allocator overhead, independent checking, serialization, runtime,
transport, publication, wall time and economic cost are **NOT OBSERVED**, never
zero. Diagnostics that scan `best_proposed_index` use a separate observer meter.

The test profile constants and i128 arithmetic are proposed implementation
choices, not adopted joint wire widths or owner campaign limits. Every plan
must supply its ceilings; there is no default launch profile or executable.
Rustfmt and exact patch round trips are the only executed checks in the delivery.
See the enclosing packet's `TEST_MANIFEST.json`, `ACCOUNT.md`,
`COMPILE_RISKS.md` and `HANDOFF.md` for qualification and later writer commands.
