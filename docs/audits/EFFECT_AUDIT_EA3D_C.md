# EffectAudit EA-3D-C Conformance Audit

Status: EA-3D provisional operational authority complete; stopped before EA-3E

Starting authority: `6c8d54646f7d5128df3f96e2bb8f5469c49de2ab`

Starting tag: `loom-v0.3.2-ea3d-b`

Implementation commit:

- `1aad40715aa80818e34d76bbb2a008894abe16fb` — Integrate combined EA-3C and
  EA-3D resolution

## Result

EA-3D-C completes the private operational-control milestone. One owning
transaction reserves all OptionMap, VectorMap, and Iterate coordinates before
resolution, fills their occurrence-specific equations in one coordinate
domain, resolves callable and control authority together, independently
reconstructs the result, and publishes one crate-private
`Ea3dReadyOperationalProgram` only after final validation.

The control-free route does not rerun EA-3C. It validates and wraps the exact
already-complete artifact. The control-bearing route owns its prepared source,
EA-2 structure, EA-3B V2 SCC authority, sealed bounds, control arena, resolved
operational arena, summaries, equation sets, manifests, may-failure indexes,
and pending obligations inseparably until the single publication edge.

## Iterate equation

Each static Iterate occurrence has one finite compiler equation with
`ControlRecurrenceKind::PotentiallyUnboundedStateRecurrence`:

```text
C = invariant flattened capture prefix
S = evolving state suffix

iterate(C, S):
    step(C, S)
    inl(A)  -> exit(A)
    inr(S') -> iterate(C, S')
```

The stored equation retains the exact owner, occurrence path, W1 iteration
site, step node and occurrence, nonempty relative step path, flattened capture
count and semantic objects, state semantic objects, left result, right next
state, and self backedge. Recursive logical-product flattening uses an explicit
stack, rejects semantic-object cycles, and charges every component and
reconstruction step.

Captures and state are disjoint. At least one state component is required. The
right payload must equal the evolving state and the left payload must equal the
semantic result. A shared Iterate node at two structural paths receives two
equations. An effectful traversal inside the step remains beneath the recurring
`Repeat` authority rather than being hoisted to a one-time prefix.

Without a termination-certificate channel, Iterate contributes
`GeneralRecursive`; an unknown step remains `Unknown`. Recoverable failures are
retained independently. This is not EA-3E nonreturn or endpoint authority.

## Production callback provider

The production provider exists only inside the live combined resolver. It maps:

- an internal closed arm to the exact current SCC equation set and member;
- an external closed arm to the exact current definition summary;
- OpenExplicit to the exact session-bound contract and claim origin; and
- MaximalUnknown to the exact topology-bound protocol authority.

For recursive callable/control dependencies, the resolver reserves the current
SCC equation-set coordinate before resolving member bodies. The provider can
therefore project the exact current member during callback construction without
fabricating a summary or accepting caller-authored authority. Provider errors
are structured and fail closed on member, target shape, invocation, projection,
identity, bound lookup, and bound validation mismatches.

## Combined expression and completeness authority

`ResolvedOperationalExprNode::Control` pairs each operational occurrence with
its exact `ResolvedControlEquationId`. Independent readiness validation checks
both directions and rejects missing, duplicate, foreign, wrong-kind, and
tampered relations.

Final completeness is reconstructed as a canonical duplicate-free union of:

```text
CallableMember { equation_set, member }
Control { equation }
```

Acyclic wrappers inherit nested requirements. Complete candidates can compare
immediately against an explicit bound; a violating complete candidate aborts
the transaction. Equation-dependent candidates create fresh obligations.

The final may-failure index is rebuilt once per definition from the completed
current equation system. It may deduplicate identities for query purposes but
does not replace or flatten the ordered causal failure expression. VectorMap
with an unknown callback therefore retains known `AllocationFailure` and
`contains_unknown = true`.

## Fresh obligations

Pending records are reconstructed from current-artifact coordinates and
canonically ordered by typed identities rather than debug text or arena
allocation order.

| Controlled case | KnownCandidateConformance | OpenProtocolProvenance |
| --- | ---: | ---: |
| complete satisfying closed candidate | 0 | 0 |
| complete violating closed candidate | transaction rejected | 0 |
| recursive/equation-dependent closed candidate | 1 | 0 |
| OpenExplicit traversal | 0 | 1 |
| MaximalUnknown traversal | 0 | 0 |

The recursive-candidate record retains a nonempty callable-member requirement
and the exact control equation. The open record retains its occurrence,
callback path, protocol, explicit bound, and stable claim origin. Independent
tampering of arm, control requirement, claim origin, or expression/control edge
is rejected before publication.

## Controlled fixture counts

| Fixture | Definition summaries | Control equations / typed dependencies | Pending obligations |
| --- | ---: | ---: | ---: |
| control-free identity pass-through | 1 | 0 / 0 | 0 |
| closed OptionMap | 2 | 1 / 1 | 0 |
| closed VectorMap | 2 | 1 / 1 | 0 |
| one Iterate occurrence | current definitions covered once | 1 / 1 | 0 |
| shared Iterate at two paths | current definitions covered once | 2 / 2 | 0 |
| traversal nested in Iterate | current definitions covered once | 2 / 2 | 0 |
| OpenExplicit VectorMap | current definitions covered once | 1 / 1 | 1 provenance |
| MaximalUnknown VectorMap | current definitions covered once | 1 / 1 | 0 |
| recursive traversal candidate | current definitions covered once | 1 control plus callable member | 1 candidate |

Every definition receives exactly one current summary and one conservative
may-failure index. The table deliberately avoids inventing fixture-local arena
numbers where the crucible asserts relational completeness rather than a fixed
definition count.

## Transaction, budgets, and stack safety

All C-specific limits pass at their measured charge and fail one below:

- Iterate equations, semantic components, recurrence references, projection,
  and reconstruction;
- combined equation work and candidate-summary references;
- pending-obligation construction and validation; and
- readiness reconstruction.

Injected failures cover pass-through validation, production-provider binding,
first Iterate equation, capture/state and nested-relation validation, combined
expression/callable construction, control completion, summary and may-failure
projection, obligation construction/validation, readiness reconstruction, and
final sealing. No failure publishes a ready artifact.

The combined success path and late final-seal failure clean up on a 512 KiB
stack. During the commit gate, the existing deep control-free Route-A test
exposed that control-only temporaries had entered every recursive structural
frame. The repair moved traversal and Iterate work into nonrecursive helpers
and carries the single live control transaction behind one owning box. The
original unchanged 512 KiB Route-A crucible then passed, as did the combined
EA-3D lifecycle crucible.

## Pass-through and firewall

The pass-through crucible proves one EA-3C invocation total, zero additional
invocations inside EA-3D, one unchanged definition summary, zero control
equations, and no rebuilt authority.

Only this module can construct `Ea3dReadyOperationalProgram`. There is no
production A-ready or B-ready typestate, raw-parts constructor, detached
snapshot pairing, or downstream consumer. Pipeline, signing, representation,
SSA, ownership, and native modules do not name the provisional type.

## Focused coverage

- 123 private control tests (the frozen A/B authority);
- 79 effect-resolution tests, including 14 EA-3D-C integration, tamper,
  resource, lifecycle, and firewall crucibles;
- 166 effect-preparation tests;
- 15 structural tests;
- 38 SCC tests; and
- 56 callable-materialization tests.

Together with inherited EA-3P/EA-3C coverage, these exercise the 93 normative
EA-3D crucibles.

## Validation

Environment:

```text
toolchain = stable-x86_64-pc-windows-msvc
CARGO_TARGET_DIR = C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS = 2
```

| Command | Result |
| --- | --- |
| focused private control tests | 123 passed; 0 failed |
| `effect_preparation` | 166 passed; 0 failed |
| `effect_resolution` | 79 passed; 0 failed |
| `effect_structure` | 15 passed; 0 failed |
| `effect_scc` | 38 passed; 0 failed |
| `callable_materialization` | 56 passed; 0 failed |
| default library | 699 passed; 0 failed |
| all-feature library | 1,095 passed; 0 failed |
| all targets | 699 library; 1 binary; 7 characterization; 24 LIR golden; 67 native-JIT; 2 negative-ABI; 4 storage-legalization passed |
| focused LIR golden | 24 passed; 0 failed |
| focused native-JIT | 67 passed; 0 failed |
| `cargo check --all-features -j 2` | passed; established warnings only |
| formatting and whitespace | passed |
| specification manifest | passed |

## Conformance disposition

`TARGET-PIPE-008` remains `PARTIAL_CURRENT_IMPLEMENTATION`. EA-3D now has its
provisional ready authority for control-free, OptionMap, VectorMap, and Iterate
programs. EA-3E endpoint/nonreturn refinement, EA-4 obligation discharge,
`EffectAuditedMonoCatProgram`, UsageLinearityAudit, target signing,
optimization, representation classification, ownership elaboration, ordinary
traversal signature/lowering support, and general multi-component Iterate
physical lowering remain explicitly unimplemented.
