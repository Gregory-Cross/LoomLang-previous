# Certified categorical e-graph benchmark

This benchmark measures the feature-gated categorical optimizer across its
semantic, physical, and native boundaries. It is telemetry, not a correctness
substitute: the normal differential and certificate-replay tests remain the
conformance gate.

Run a release measurement from the repository root:

```powershell
cargo run --release --example categorical_egraph_benchmark `
  --features categorical-egraph-pilot -- `
  --iterations 1000 `
  --stack-mode extended `
  --output docs/benchmarks/baselines/categorical-egraph-windows-x86_64.json
```

`--stack-mode normal` runs the ordinary corpus on the process main stack and is
the smoke-test mode. `--stack-mode extended` adds the pathological depth case
and uses a recorded 16 MiB worker-thread stack. This is a benchmark-harness
property, not a change to Loom's generated-code stack policy.

## Corpus

The executable corpus includes:

- three product/projection arithmetic regions that should reduce;
- a materialized-sum injection/case region;
- a 64-level `resource_limit_identity_chain`, in extended mode only, that
  exercises resource-limited fallback.

An optimizer-boundary corpus also verifies that recursive and closure-heavy
definitions are excluded without mutation. It includes a compiler-shaped module
with hundreds of nodes, shared primitives, many independent product regions,
static-call boundaries, and a control-flow boundary at moderate depth. Runtime
dictionaries are introduced after this MonoCat optimization boundary and remain
covered by their native dispatch, ownership, and drop audits.
Evidence-authorized monoid-unit rules are covered by the typed pilot until live
evidence metadata is threaded into the integrated benchmark.

## Recorded measurements

Each executable case records:

- reachable MonoCat nodes before and after optimization;
- LIR and backend-legal instruction counts;
- emitted native bytes for the Loom function body;
- optimizer time, peak e-nodes/e-classes, certificate length, and fallback;
- bounded candidate counts, valid candidates, physical frontier size, selected
  hash/index/profile, and per-candidate semantic and exact physical costs;
- candidate generation, classification, SSA, ownership validation, storage
  legalization, and selection time;
- heap allocations, retains, releases, indirect calls, and branches;
- median host invocation time.

The report also records total optimizer and native compilation time, target,
build profile, iteration count, and harness stack size.

Native bytes intentionally exclude the stable host export wrapper.
`median_host_invoke_nanos` includes artifact lookup, argument validation,
result-area setup, status handling, the native transition, and result
reconstruction. It is not a direct timing of a one-instruction body. A future
native batch wrapper may measure body-plus-loop cost without paying that host
boundary on every iteration. Runtime telemetry is not used for extraction.
Compare timings only across repeated runs on the same machine. Structural
counters and fallback classifications are the appropriate first regression
signals.

## Promotion policy

Do not establish hard timing or memory budgets from one host or one run.
Collect release reports across representative workloads first, then define
separate budgets for fast-compile, balanced, and AOT/MAE profiles. The feature
remains disabled by default while that baseline is being characterized.

The current schema is version 3. It retains at most four certified candidates,
runs each through the production target-aware planner, Pareto-prunes complete
physical vectors, and records the explicit selection profile. Cache-hit fields
are nullable until the corresponding production planners expose stable cache
telemetry. Any future cross-candidate cache must include all context that
affects ownership, storage, CFG placement, and target legality; a categorical
node ID and ownership convention alone are not a sufficient cache key.
