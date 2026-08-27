# EA-3D-A Implementation Review Input

Authority reviewed: `a29ac0dd033df6b3fa6010788f67f90f3f78c799`

Implementation reviewed: `8ba662c` (`Add private EA-3D control and OptionMap authority`)

Primary source: `src/compiler/effect_control.rs`

Registration point: `src/compiler/effect_preparation.rs`

## Review boundary

The implementation is private machinery only. `effect_preparation` declares
`effect_control` with private module visibility. `effect_control` exports no
`pub`, `pub(crate)`, raw-parts constructor, ready typestate, or transition used
by production. Its owning transaction retains the exact prepared route and all
derived authority together. Production preparation continues to stop at
`RequiresControlResolution`.

## Exact private type inventory

The following definitions are all private to `effect_control`:

| Source lines | Authority |
| --- | --- |
| 32–44 | Typed `ResolvedControlEquationId`, `ResolvedTraversalCallbackBindingId`, and `ResolvedControlExprId` namespaces |
| 47–75 | Control kind, prepared site, complete occurrence coordinate, recurrence class, and reservation |
| 78–100 | Expression edge, `ResolvedControlEquation::OptionMap`, and exact Option region/arms/callback |
| 103–145 | Per-dynamic-entry binding scope; closed/open/maximal-unknown dispositions; candidate arms; symbolic internal/external targets |
| 149–175 | Typed callable-member/control requirements and completeness states |
| 181–206 | Sealed callback-behavior provider and Option arm/projection records |
| 208–254 | Inseparable arena, checked limits, and measured usage |
| 258–324 | Resource identities, seven injection points, and structured errors |
| 326–390 | Checked per-resource and aggregate budget meter |
| 393–399 | Owning `ControlResolutionTransaction` |

Representative identity definitions:

```rust
struct ResolvedControlEquationId(u32);
struct ResolvedTraversalCallbackBindingId(u32);
struct ResolvedControlExprId(u32);

struct ResolvedControlCoordinate {
    occurrence: OperationalOccurrenceKey,
    node: MonoCatId,
    kind: ResolvedControlKind,
    prepared_site: PreparedControlSite,
}
```

The namespaces are separate Rust types. Complete coordinates combine owner and
structural path through `OperationalOccurrenceKey`, exact node, control kind,
and prepared site. Numeric arena identity alone is never a semantic merge key.

## Construction and visibility

The only constructor is private `ControlResolutionTransaction::begin`
(`effect_control.rs:401`). It consumes `Ea3dPreparedOperationalProgram`, first
revalidates its sealed source, topology-bound bounds, and EA-3B source relation,
then derives all occurrence coordinates from its owned inventory. It accepts no
caller-authored topology, inventory, candidates, bounds, protocol table, route,
or structural program.

`resolve_option_maps` (`effect_control.rs:508`) consumes the transaction and a
sealed private callback-behavior provider. It returns the same private
transaction only after complete validation. The provider trait itself is
private (`effect_control.rs:182`) and has no production implementation in this
checkpoint. Controlled providers exist only under `#[cfg(test)]`.

## Reservation and fill logic

`begin` reconstructs OptionMap, VectorMap, and Iterate coordinates, attaches
canonical owner bytes, and sorts by owner bytes, structural path, kind, and
prepared site. It reserves dense equation and expression IDs before any body is
filled and rejects duplicate complete coordinates.

`fill_equation` (`effect_control.rs:880`) rejects foreign IDs, duplicate fills,
wrong kinds, and equation/occurrence mismatch. `validate_private_complete`
(`effect_control.rs:1105`) independently checks expression-to-equation,
equation-to-occurrence, equation-to-binding, arm identity, callback cardinality,
and projection relations. Missing bodies or projections fail closed.

## Callback binding reconstruction

`build_binding` (`effect_control.rs:595`) reconstructs the exact W1 traversal
site and compares owner, node, structural path, callback component path, local
protocol, and canonical protocol. It then:

- consumes closed candidates in exact W1 order without sorting or repairing;
- retains current `DefId`, complete canonical definition identity, global arm
  ordinal, and exact internal/external EA-3B relation;
- resolves open bindings only through the exact sealed bound snapshot and
  retains the bound handle and stable claim origin; or
- retains maximal unknown's exact protocol without fabricating a bound.

`reconstruct_candidate_arm` (`effect_control.rs:690`) checks exact call-edge
kind, source member, occurrence, callback path, dispatch arm, target member or
canonical target, and SCC relation. `validate_binding_reconstruction`
(`effect_control.rs:812`) rebuilds the complete binding independently and
compares it with stored authority. The stored-tamper crucible proves this is not
a self-validation-only path.

`TraversalBindingScope::PerDynamicTraversalEntry` is the sole binding scope.
The record describes one stable callback choice during one dynamic traversal
invocation, not a compile-time-global arm. Binding construction creates no
operational event.

## OptionMap equation and projection

`build_option_equation` (`effect_control.rs:832`) locates the exact EA-2
structural occurrence iteratively and requires:

```text
OptionNone
OptionSome
CallbackCardinality::AtMostOnce
exact callback occurrence and local protocol
closed/open shape agreement
```

The resulting equation is a `FiniteCarrierTraversal`, retains the exact EA-2
region and arm identities, and sets Some callback cardinality to one.

`project_option` (`effect_control.rs:909`) projects one shared equation into all
four semantic dimensions. None is empty and proven total. Some receives the
exact bound or candidate callback behavior. Closed candidates are joined only
for summary querying; their original ordered arms remain stored in the binding.
OpenExplicit reads the exact sealed contract without proving it. MaximalUnknown
creates unknown expressions and totality.

`conservative_totality` (`effect_control.rs:1210`) uses the order:

```text
ProvenTotal < StatusPartial < GeneralRecursive < Unknown
```

No allocation, rollback, result publication, ownership event, or callback
argument evaluation is added by OptionMap projection.

## Completeness groundwork

`paired_option_completeness` (`effect_control.rs:1001`) preserves the exact
Control requirement until the equation is filled and paired. Complete nested
authority plus a filled equation may become Complete. Recursive providers can
retain exact symbolic CallableMember requirements. `join_completeness` and
`canonical_completeness` canonicalize construction by complete coordinates;
`validate_completeness` rejects duplicate or noncanonical stored authority.

This checkpoint does not mint `DefinitionOperationalSummaryId`,
`OperationalSccEquationSetId`, final may-failure indexes, conformance records,
or pending obligations.

## Errors, ceilings, and lifecycle

`ControlResolutionError` (`effect_control.rs:282`) distinguishes prepared-source
rejection, explicit VectorMap/Iterate deferral, duplicate/missing/foreign/wrong
equations, reference mismatch, traversal/binding/arm errors, foreign bounds,
noncanonical requirements, unavailable callback behavior, budget exhaustion,
and injected failure.

The default checked ceilings (`effect_control.rs:228`) are:

| Resource | Limit |
| --- | ---: |
| Reserved equations | 16,384 |
| Callback bindings | 16,384 |
| Candidate arms | 65,536 |
| Binding reconstruction work | 262,144 |
| OptionMap equations | 16,384 |
| Control references | 262,144 |
| OptionMap projection work | 2,097,152 |
| Completeness requirements | 262,144 |
| Aggregate work | 4,194,304 |

All increments use checked arithmetic. Every nonaggregate charge also charges
aggregate work. Focused tests measure every resource independently, accept the
exact charge, and reject one below it. Seven injected stages cover reservation,
first binding, reconstruction, first equation, projection, completeness, and
final validation. Success and late failure drop on a 512 KiB stack.

## Test-only surface and architecture guards

The test module begins at `effect_control.rs:1254`. Parent fixture helpers were
changed only to `pub(super)` inside `effect_preparation`'s `#[cfg(test)]` module,
so they remain absent from production authority. The internal closed fixture
forms a real helper/owner SCC rather than fabricating a relation.

The 59 tests include the numbered 1–56 contract crucibles plus explicit
VectorMap/Iterate deferral and stored-binding reconstruction tamper rejection.
Source architecture guards inspect only the production portion before
`#[cfg(test)]` and require the absence of public visibility, partial ready
typestates, later-phase consumers, candidate/SCC discovery, and newly supported
collection lowering.

## Adversarial-review focus

Review should concentrate on:

1. whether conservative projections leave ordered binding-arm authority intact;
2. whether any EA-3C summary/equation coordinate is fabricated prematurely;
3. whether `PerDynamicTraversalEntry` is preserved rather than interpreted as
   a static-global selection;
4. whether stored bindings are reconstructed from independent sealed authority;
5. whether any private object can escape, be published, or satisfy a later
   phase boundary; and
6. whether VectorMap, Iterate, combined resolution, EA-3E, or EA-4 work has
   accidentally entered the checkpoint.

The implementation currently passes all focused, inherited, all-feature,
all-target, LIR golden, and native-JIT regressions recorded in
`EFFECT_AUDIT_EA3D_A.md`.
