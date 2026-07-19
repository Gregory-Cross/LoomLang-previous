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
  --output docs/benchmarks/baselines/categorical-egraph-windows-x86_64.json
```

The harness uses a recorded 16 MiB worker-thread stack so the deep composition
case does not inherit the smaller Windows process-main stack. This is a
benchmark-harness property, not a change to Loom's generated-code stack policy.

## Corpus

The executable corpus includes:

- three product/projection arithmetic regions that should reduce;
- a materialized-sum injection/case region;
- a 64-level composition chain that exercises resource-limited fallback.

An optimizer-boundary corpus also verifies that recursive and closure-heavy
definitions are excluded without mutation. Runtime dictionaries are introduced
after this MonoCat optimization boundary and remain covered by their native
dispatch, ownership, and drop audits. Evidence-authorized monoid-unit rules are
covered by the typed pilot until live evidence metadata is threaded into the
integrated benchmark.

## Recorded measurements

Each executable case records:

- reachable MonoCat nodes before and after optimization;
- LIR and backend-legal instruction counts;
- emitted native bytes for the Loom function body;
- optimizer time, peak e-nodes/e-classes, certificate length, and fallback;
- heap allocations, retains, releases, indirect calls, and branches;
- median JIT invocation time.

The report also records total optimizer and native compilation time, target,
build profile, iteration count, and harness stack size.

Native bytes intentionally exclude the stable host export wrapper. JIT timing
is sensitive to host load and call overhead; compare it only across repeated
runs on the same machine. Structural counters and fallback classifications are
the appropriate first regression signals.

## Promotion policy

Do not establish hard timing or memory budgets from one host or one run.
Collect release reports across representative workloads first, then define
separate budgets for fast-compile, balanced, and AOT/MAE profiles. The feature
remains disabled by default while that baseline is being characterized.

The next extraction milestone may retain a small deterministic candidate
frontier and run exact downstream physical planning. Any cross-candidate cache
must include all context that affects ownership, storage, CFG placement, and
target legality; a categorical node ID and ownership convention alone are not
a sufficient cache key.
