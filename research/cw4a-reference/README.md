# CW4A reference and proposed REFERENCE_CONTROL adapter

**OUTSIDE PATCH. NOT APPLIED; INTEGRATION NATIVE TESTS NOT RUN.**

This private standalone Rust crate remains outside Loom's production workspace.
Its proposal kernels and static/mask/use preparation are unchanged. Draft reports
remain unverified: `DraftReport::checked_result()` still returns its hold set.

The proposed `reference_control` module calls the independently authored
`loom_external_tsp_checker::check_mathematics` through a local path dependency.
It freezes owned reference requests, accepts only direct checker responses for
that exact pending object, and publishes consistent global-original U/L values
only after acceptance. Private request, response and CheckedResult constructors
prevent promotion through producer flags or imported replies. Rejected,
interrupted, stale, wrong-request and resource-limited paths install no fact;
old publications and spent prefixes survive. Redundant valid values preserve
the original publication.

[REFERENCE_CONTROL.md](REFERENCE_CONTROL.md) specifies the exact proposed typed
mode, shapes, custody, profile, outcomes and retained holds. This reference-only
mode is not a Loom receiver, canonical wire encoding, authenticated external
transport, registered VERIFIED receipt, source authority or pilot authorization.
The independent checker's wire and held-receiver APIs remain unchanged.

The controller requires explicit profile values and keeps cumulative adapter and
checker meters; it does not renew credit per request. They are local semantic
operation/requested-vector-payload/scratch-cell counters, not elapsed time,
physical RAM or full economics. Caller-owned input/proof storage, Rc metadata,
transport, serialization, clocks, cleanup reserves and the complete six horizons
remain NOT OBSERVED/HELD. Hard process kill or allocation abort promises no new
cleanup or unsaved publication.

The path-only lockfile is manually prepared and has not been Cargo-resolved.
The repository root and checker lockfiles are unchanged. GNU 1.96.1, edition
2024 remains the planned baseline. Native command selections, ACCOUNT.md,
COMPILE_RISKS.md and exact pre/post bindings are in the enclosing A0182 packet.
The supplied 9-to-10 comb is calibration, not a fair pilot, nonterminal retirement
or D3 discovery result. D5's numerical rules and all broader authority stay HELD.
