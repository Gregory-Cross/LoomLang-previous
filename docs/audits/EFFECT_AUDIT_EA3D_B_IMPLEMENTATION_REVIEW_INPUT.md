# EA-3D-B Implementation Review Input

Starting authority: `loom-v0.3.2-ea3d-a` at
`f993fab85a7663e920deaef9a757de52f2325443`

Implementation reviewed: `08d28db` (`Add private VectorMap finite-control authority`)

Changed source:

- `src/compiler/effect_control.rs`
- `src/compiler/effect_preparation.rs` (test-only fixtures)

Normative contract: `docs/compiler/EFFECT_AUDIT_EA3D_CONTROL_RESOLUTION.md`

## Review boundary

This is private machinery only. No production callback provider, ready
typestate, current-artifact final summary/equation authority, Iterate
recurrence, or downstream compiler transition is introduced. Production
preparation still returns `RequiresControlResolution` for control-bearing
programs.

## Exact private additions

| Source lines | Authority |
| --- | --- |
| `effect_control.rs:90–147` | `ResolvedControlEquation::VectorMap`, finite recurrence, exact intrinsic counts, and typed callback continuations |
| `effect_control.rs:262–280` | Vector projection and known-plus-unknown may-failure authority |
| `effect_control.rs:292–386` | Eight B limits, usage counters, resource identities, and failure-injection stages |
| `effect_control.rs:753–816` | Consuming VectorMap-only private transaction path |
| `effect_control.rs:819–956` | EA-2/source/EA-1 reconstruction and causal equation construction |
| `effect_control.rs:959–1049` | Recurrence-scoped effect/failure/resource/totality projection |
| `effect_control.rs:1052–1127` | Sealed callback behavior and iterative may-failure query |
| `effect_control.rs:1130–1149` | Independent equation reconstruction |
| `effect_control.rs:1681–1805` | Complete private relation and derived-view validation |
| `effect_control.rs:1809–1877` | Independent may-failure reconstruction and exact EA-1 intrinsic validation |
| `effect_control.rs:3090–4094` | 63 numbered B crucibles plus derived-index tamper test |
| `effect_preparation.rs:3029–3316` | Test-only closed singleton, two-candidate, and mixed internal/external VectorMap fixtures |

All records, fields, transitions, errors, and provider traits remain lexically
private to `effect_control`.

## Equation construction

`resolve_vector_maps` consumes the owning transaction, rejects Iterate and
mixed OptionMap input at this private B-only entry, reuses A's exact binding
reconstruction, fills the reserved equation, projects behavior, independently
reconstructs the equation, and performs final private validation.

`build_vector_equation` locates the exact occurrence in the EA-2 structural
program and requires the exact region, allocation-failure, allocation-success,
callback-failure, callback-success, rollback, publication, cardinality,
occurrence, protocol, and closed/open shape. It also verifies that the source
node is exactly `CatPrimitive(VectorMap)` and derives local facts through the
sealed EA-1 authority.

The callback invocation owns three typed continuations:

```text
success             -> exact callback-success outcome -> same recurrence
recoverable failure -> exact callback-failure outcome -> prefix rollback
nonreturn           -> no recoverable rollback or publication claim
```

Exhaustion alone owns `ResultPublication`. Allocation failure cannot enter the
recurrence.

## Callback binding and projection

The equation stores one `ResolvedTraversalCallbackBindingId`. Its scope remains
`PerDynamicTraversalEntry`; the recurrence refers back to that one binding.
No per-element candidate choice is constructed.

Closed summary projection conservatively joins behavior without changing the
stored ordered arms. OpenExplicit reads its exact sealed contract.
MaximalUnknown uses the maximal unknown summary and creates no bound or final
obligation.

The VectorMap projection wraps callback effects, failures, and resources in
recurrence. It preserves the outer allocation attempt and result/rollback
frame. Totality joins the intrinsic `StatusPartial` floor with callback
totality. The may-failure view always retains `AllocationFailure`, adds known
callback cases in deterministic order, preserves a separate unknown flag, and
is independently reconstructed from the stored failure tree during final
validation.

## Exact-once intrinsic evidence

`validate_vector_intrinsic` constructs the authoritative expected EA-1 local
summary and requires byte-for-structure equality with the independently derived
facts. The stored exact-once counters must remain:

```text
allocation_attempts = 1
allocation_failure_cases = 1
status_partial_contributions = 1
```

The core-frame tests separately prove that allocation failure has no callback,
rollback, or publication continuation and that the generic projection cannot
duplicate intrinsic authority.

## Reconstruction and tamper rejection

Equation reconstruction calls `build_vector_equation` again from sealed
structural and source authority without charging or accepting the stored body.
The final validator checks every typed relationship. Dedicated tests tamper the
callback-success relation, EA-2 outcome, rollback, publication, binding,
recurrence cardinality, and derived may-failure view; all fail closed.

## Budgets, failure injection, and lifecycle

B adds checked independent counters for equations, recurrence references,
callback edges, intrinsic validation, projection, may-failure queries,
reconstruction, and aggregate B work. Test 53 measures all eight, accepts each
exact charge, and rejects one below it.

The eight B injection points are:

```text
FirstVectorMapEquation
VectorIntrinsicConsumption
CallbackRecurrenceConstruction
CausalOutcomeConstruction
VectorProjection
MayFailureGroundwork
VectorReconstruction
VectorPrivateFinalValidation
```

Every injected failure returns no transaction. Deep accepted recurrence and a
late injected failure both construct and drop on a 512 KiB stack.

## Focused test mapping

The individually named `vector_01` through `vector_63` tests map directly to
the 63 required contract crucibles in order. A separate
`vector_may_failure_tamper_is_rejected_by_independent_reconstruction` test
covers derived-index tampering. The complete private-module result is 123
passed: 59 inherited A tests, 63 numbered B tests, and one extra tamper test.

## Explicit deferrals

The implementation does not add:

- Iterate recurrence;
- a combined EA-3C/EA-3D resolver or production callback provider;
- final summaries, equation sets, manifests, indexes, or obligations;
- `Ea3dReadyOperationalProgram` or a partial B-ready typestate;
- semantic-signature inference or normal collection-map lowering;
- ownership, representation, physical vector layout, runtime, or native work;
- EA-3D-C, EA-3E, or EA-4.

## Review focus

Adversarial review should concentrate on:

1. whether callback outcome continuations are causally tied to one invocation;
2. whether the per-dynamic-entry binding can accidentally be reselected per
   element;
3. whether EA-1 allocation/partiality authority appears exactly once;
4. whether unknown callback authority preserves the known outer frame;
5. whether equation and derived may-failure tampering are independently
   rejected; and
6. whether any private B object can escape or satisfy a later phase boundary.

The full validation matrix and exact counts are recorded in
`docs/audits/EFFECT_AUDIT_EA3D_B.md`.
