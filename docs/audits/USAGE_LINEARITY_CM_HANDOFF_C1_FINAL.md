# UL-CM-HANDOFF-C1 Final Reconciliation

Status: accepted and frozen after the final bounded recursive-current
correction.

Reviewed checkpoint:

```text
fb3173a16522c2e077033094be2d780ff65630d8
Harden the UsageLinearity CM handoff contract
```

No Rust source, EffectAudit semantics, UsageLinearity implementation, target,
roadmap, backend, or production pipeline behavior changed.

## Narrow review disposition

Two independent narrow reviews returned:

```text
GO WITH ONE BOUNDED C1 CORRECTION
```

Both accepted without further correction:

1. exact protocol declaration identity distinct from semantic content and local
   lookup identity;
2. source-application-aware logical parameter usage profiles;
3. occurrence-local candidate-origin authority.

Both identified the same current-source contradiction in the lifetime clause:
recursive-current authority is produced by both `CatFix` and a `CatCurry` whose
exact `recursive_callable_sites` authority marks the construction recursive.

## Final recursive-current rule

```text
RecursiveCurrentLifetimeV1

FixConstruction
    -> CapturedEnvironment

CurryConstruction marked by sealed recursive-callable site authority
    -> CapturedEnvironment
       regardless of ordinary logical capture count

ordinary nonrecursive Curry
    zero ordinary captures    -> NoCaptures
    one or more captures      -> CapturedEnvironment

CurrentClosureReference
    -> inherits exact enclosing recursive-construction requirement
       (Fix or recursive Curry)
    -> mints no independent lifetime, retention, duplication, escape,
       or static-root authority
```

The selector is the sealed recursive-callable construction/site and helper
authority. The compiler must not infer recursion from ordinary capture count,
the presence of a `CatCurrentClosure` discovered in a helper, or physical
closure/layout facts.

## Final crucible 59

Crucible 59 now requires:

1. `CatFix` with an empty ordinary capture list reconstructs
   `CapturedEnvironment / RecursiveCurrentLifetimeV1`;
2. recursive `CatCurry` with an empty ordinary capture list reconstructs the
   same class and rule;
3. an otherwise equivalent nonrecursive zero-capture Curry reconstructs
   `NoCaptures`;
4. `CurrentClosure` inherits the exact enclosing recursive construction;
5. `CurrentClosure` cannot independently strengthen lifetime, retention,
   duplication, escape, or static-root authority;
6. physical closure/layout evidence cannot substitute for recursive-current
   semantic authority.

## Frozen boundary

- the producer census and other three C1 clauses are accepted;
- the UsageLinearity umbrella contract and EffectAudit remain frozen;
- no target or roadmap clarification is required;
- V4 artifacts remain immutable;
- V5 CM publication still requires fresh EA-1 through EA-4 reconstruction;
- production remains stopped at `UsageLinearityAuditUnavailable`;
- this freeze does not itself authorize Rust implementation.

The next allowed checkpoint is a separately specified and reviewed
UL-CM-HANDOFF implementation checkpoint.

## Validation

| Gate | Result |
|---|---|
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | passed |
| `cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest` | passed |
| conformance matrix structure | 165 rows, 165 unique keys, 13 columns |
| changed Markdown fences | balanced |
| docs-only production firewall | passed; no Rust or Cargo file changed |
| `git diff --check` | passed |
