# The usage lattice on the public native route (cloud session 6, experiment 3)

Branch `cloud/lattice-native-route-1`. It is `origin/cloud/first-native-run-spike-1` with `cloud/usage-lattice-prototype-1` merged in.
The merge had one conflict: both branches added a read-only predecessor accessor in `publication.rs`, and I kept both. The prototype's
wrapper types are renamed `Lattice*`, because the spike also defines `UsageAuditedCompilation`.

Runs were made here (Linux, Rust 1.97.0, debug build) and are indicative only. Labels: SOURCE, INFERENCE.

## What changed in the route

SOURCE (`src/compiler/pipeline.rs`):
- `CompilerPipeline::audit_usage` now calls the usage-lattice audit, `usage_report_with_policy`, instead of the spike's
  refuse-by-default audit.
- `CompilerPipeline` gains `with_usage_policy`. The default is today's record (`RequiredFlags`).
- **Nothing downstream changed:** the O0 retain, target signing, classification, SSA lowering, LIR validation, legalization and the JIT.

## The census

`tests/lattice_native_route.rs` (`lattice_public_route_census`, ignored by default, about 134 s) sends every fixture that reaches the
audit through the public route:
- **Audit, both policies.** The route runs under the default policy. If the default refuses, it runs under the counterfactual instead, so
  the downstream stage is still observed.
- **Native compile.** Each fixture is lowered and compiled natively, or the stopping stage is recorded.
- **The run.** The entry (`main`, else the first definition) runs with every argument set to 3. A curried entry is applied one stage per
  argument, as the spike does. The native result is compared with the LIR interpreter on the same published LIR.
- **Output:** one row per fixture in `cloud-reports/LATTICE_NATIVE_ROUTE.tsv`.

### Results (run here, 45 fixtures)

| Outcome | Default policy | With counterfactual for the 9 it refuses |
|---|---|---|
| Accepted by the usage audit | 36 | 45 |
| Compiled natively through the public route | 35 of the 36 | 38 of 45 |
| Run natively, result equal to the interpreter | 31 | **34** |
| Run natively, both engines fail identically (division by zero: native trap, interpreter error) | 2 | 2 |
| Compiled, not run: the entry returns a closure, and the harness only invokes scalar results | 2 | 2 |
| Native result differs from the interpreter | **0** | **0** |

So **33 of 36 audit-accepted fixtures run natively end to end** with matching results (31 equal, plus 2 identical traps). Two more
compile but return closures, and one stops in SSA lowering. Under the counterfactual, `demo/03_shared_closure_graph`, `lir/wrap_shared`
and `lir/wrap_shared_twice` also compile and run natively, with results equal to the interpreter's.

### What stops the rest, grouped

| Stage | Count | Reason | Fixtures |
|---|---|---|---|
| LIR ownership validation | 6 | `call … argument 1 value … has ownership Static, expected Consumed`: a static (declared-function) reference passed where the callee's ABI expects an owned closure | `returned_callable/A`, `B`, `LET`, `SCALAR`, `TOP`, `VARIABLE` (all audit-refused by default) |
| SSA lowering | 1 | `CallAbiMismatch { expected_components: 2, found_components: 3 }` on a recursive self-call nested inside `add{1, recur{…}}` | `demo/04_editable_mixed_recursion` (audit-accepted) |
| Harness, not a compiler stop | 2 | the entry returns a closure; scalar invocation is refused | `lir/heap_make_adder`, `backend_regression/fuel_stop_minimal_factory` |

**Which missing features would unlock the most** (INFERENCE):
- **First:** passing a declared function as a callable argument, owned-reference ownership (OD-8) in lowering. That alone blocks all 6
  `returned_callable` fixtures once the usage audit admits them. Today the usage audit refuses them anyway (section 7 of
  `USAGE_LATTICE_PROTOTYPE.md`), so they need both the protocol-guarantee answer **and** this lowering fix.
- **Second:** the recursive-call ABI mismatch inside an arithmetic context (1 fixture).
- **Already working, contrary to the spike's narrow profile:** If, direct and recursive calls, sums (`native_sum_case`, `sum_case`),
  Iterate (`iterate_countdown`), closures with captures, curried multi-argument entries, checked arithmetic and traps all run natively
  here. The spike's refusals of branches, calls and checked addition came from its own audit, not from the backend.

## The spike's own tests

`cargo test --locked --test first_native_run`: **3 passed, 1 failed.**
- **Passed:** `constant`, `product` and `scalar` run natively through the public route, with the interpreter agreeing.
- **Failed:** `usage_spike_still_refuses_programs_outside_its_profile`. It asserts that the spike's narrow audit refuses `branch`,
  `call` and `checked_add`. The lattice audit accepts all three (`branch: the spike must refuse, but admitted UsageAuditReport {...}`).
  This is the intended consequence of replacing the audit. I left the test unchanged rather than weaken it. It should be rewritten for
  the lattice's refusals, for example the `dup` and `ignore` programs from `src/compiler/usage_lattice/tests.rs`.

## Not done

- The full library suite.
- A typed argument choice per entry: every argument is the I64 value 3, so Bool-parameter entries would need their own values. None
  failed for that reason here.
- Invoking closure-returning entries.
