# EI22 upstream: source authority, I1, F/Fv and P locals

Status: COMPLETE PARAMETERIZED UPSTREAM ENVELOPE for the declared frozen interval, not an installed reservation or whole-invocation proof. Read-only source argument; no execution. Closure source digest `47d8858ff17f69fab16d5043d555ae618e560a36ee6348b3408cf0ddb54a0b41`, HEAD/index and exact files are in DEPENDENCIES.json. P line references use `ei22/rust/P-pre.rs`; relevant current P/D production code is unchanged.

## Units and source dimensions

Use P15.2 logical records. Borrowed inputs are excluded from each U; returned r is included. Equal-content independently owned projections are separate. Containers, serialized bytes, embedded identities, scalar counters and nonowning traversal frames are not records. Below, extra scalar/path/set entries and fixed constants are explicit conservative overcounts, not new canonical census rules. No successful readiness counter supplies a prefix bound.

Before frozen admission, let D be definition count; o/p the semantic-object/protocol-entry counts; e the sum of Product/Sum port multiplicities, Callable protocol links, and two domain/codomain links per protocol. Let A be the sum of source user-parameter counts for Function/Closure definitions (zero for GlobalInitializer). These are finite source counts, including malformed/failing inputs.

For the already-built, borrowed topology define T as all construction objects, L0 their total logical-capture-path count, C as the sum of structural-occurrence-list lengths over non-CurrentClosure constructions (including static references), and L as the corresponding occurrence-weighted capture-path total. These are input dimensions, not I1 outputs. Missing occurrence lists contribute zero and cause the helper to reject. Skipped construction objects still contribute T/L0 because the whole construction vector is cloned before filtering. S alone does not determine these dimensions. `CallableConstruction` and `LogicalCapturePath` are topology:55–105; occurrence lookup copies paths at I1:1025–1037.

## Source-owner authority

Write i/u/q for stored source-context import mappings, stored unit identities, and required-definition entries. Then

`r_s = 1+D`

`U_s(production) = r_s + max(20+8i+2u, 20+7q)`

`U_s(fixture) = D+4`.

I1:943–1000 first validates production source identities, then builds at most D map entries. Each map entry includes its authority enum and embedded bound/executable bytes; the set adds one aggregate. Fixture:873–916 has one session, at most D valid entries and a detached identity; a missing definition rejects before mint/insertion.

SourceIdentity:696–814 reconstructs context from reversed copied mappings. During new_observed:540–693, input mappings, constructed import entries, the unit set (at most 2i+1), and progressively moved unit-identity map coexist. The 8i allowance covers these entries even before size/duplicate guards; 2u covers stored-identity collision-index work conservatively. Twenty covers the context, detached coordinates/identities and fixed reconstruction state. Bytes/string segments are not separate authority records. Context reconstruction dies before declaration validation.

At 1565–1684, declaration keys number at most q; collision-index entries at most 6q. The six-identity vector borrows the input. One reconstructed declaration lives at a time, comprising source origin, bound authority, specialization and executable origin; all partial detached identities fit twenty. Unsupported specialization rejects at1593 before cloning its form: production cannot materialize an arbitrary substitution vector. Bound parameter binders are serialized directly (1031–1086). Mint/identity validation only owns bytes (219–253); collision checking owns its index (1751–1772). The bounds include records created before observer/resource/equality rejection.

## I1 shadow and failing prefixes

Let `n=o+p`, `sigma=o+p+5D+2C`, and

`r_H = 5+o+p+5D+5C+A+L`.

The five fixed units conservatively cover shadow, semantic table, relations, readiness and root. Owners contribute D; direct references D; usage/profile 2D; recursive records at most D. Construction references plus relation-owned references/relations contribute 3C, capture contracts C, and retained recursive-origin projections at most C. Parameters/capture paths contribute A/L. This deliberately uses D/C ceilings when fewer records actually exist.

For either traversal order, use

```
W_H = max(
  4n+2e+2,
  T+L0+5C+5D+10,
  T+L0+2C+2D+10,
  D+A+o+e+10,
  2D+3C+L+10,
  sigma+10)
U_H = 1+r_H+W_H
```

The leading one is I1Session. Its collision table stores canonical byte buffers, not another authority generation. The full potential returned footprint r_H safely covers all growing output collections and pending output records; W_H adds local scratch:

* Semantic identities:663–836. Roots/complete/active/exit stack are bounded by n; pending child entries by source ports e. A key expands at most once before completion or cycle failure. Missing targets fail before further expansion. The extra child vector and pending key are included. No acyclicity assumption is used before rejection.
* Owners:1067–1237. Whole cloned construction/capture inventory T+L0; origin buckets/tuples, coordinates, copied paths and per-helper encoded-origin projections fit 5C. Ordered definitions, unresolved/resolved/reversed lists and uniqueness keys fit 5D. Even an empty newly inserted bucket fits the fixed ten. Generated-owner failure does not allocate another generation.
* Relations:1340–1512. Whole cloned inventory, copied occurrence paths, unique-declaration projections and ordered definitions fit T+L0+2C+2D. A reference copied into the reference list and separately owned inside a construction relation are both in r_H. Detached producer/construction/declaration/protocol identities and pre-insertion references fit ten.
* Usage:1716–1869. Parameter-ID list is bounded by A before splitting fails; ordered definitions by D. Triviality inspection:1640–1663 owns a seen-object set and pending source ports, bounded by o+e+1. Pending convention/result identities/profile fields fit ten. No output arity is inferred from successful counters.
* Captures/recursive:1923–2145. Buckets/helper set fit 2D; origin pairs and their independently cloned construction/semantic projections fit 3C. L generously allows pending capture copying in addition to returned capture paths. Sorting/moving into recursive output does not duplicate a full generation; ten includes detached identities.
* Canonical shadow:2217–2316 retains eight sorted identity-section vectors together, totaling at most sigma. The final serialized payload is bytes. Fixed ten also covers transient section/root state.

I1:2333–2403 calls these phases sequentially, retaining earlier results, then moves them into one shadow. Thus the maximum, not a product of phase ceilings, suffices. If C=0, all construction-origin terms vanish, but semantic/owner/parameter records remain.

## Frozen construction and validation

Use prior closed A/B/C interfaces. Let ordered stages be `s,H,At,Ao,B,C`, with returned sizes r and all-prefix U. Set

`f = 1 + sum_j r_j`

`U_F = 1 + max_j(sum_{k<j} r_k + U_j)`.

The added one is FrozenI2paSourceInputsV1; Box containers add nothing. P:4790–4855 builds exactly this order. This accounts for earlier results on every later failure.

Reverse shadow validation has

`U_Hv = max(U_H(reverse), r_H+sigma+1)`, return zero.

P:4877–4944 owns one reverse shadow. Structural-equality bounds D:2258–2307 and their clone-byte-size helpers only borrow/fold scalars. Two canonical payload calls are sequential: first result is serialized bytes, so at most one sigma section collection is additional at a time. Root validation adds no typed reconstruction. The reverse shadow and payloads drop before A/B/C validation. Therefore

`U_Fv = max(U_Hv,U_Atv,U_Aov,U_Bv,U_Cv)`, return zero.

The original f is excluded from U_Fv and added once by P. Reverse validation borrows sources; it does not reconstruct the production source context again.

## P interval and exclusions

P:2476–2503/2555–2591 source census, 2683–3052 predecessor censuses, 3061–3183/3228–3263 D/stage censuses are borrowed traversals, lengths and checked scalar folds. No record clones or authority collections occur. Consequently `p_checkpoint=f+r_W`. Inputs drop at5473. The later source-validation helper:5018–5040 only adds injected checks around D's U_I. After I, snapshot/matches and Rc unwraps:5495–5519 copy scalar bookkeeping or move existing owners; `p_tail<=r_W` after separating fixed P overhead.

One safe fixed P allowance is `16+z`, z=fixture ordinal-map entries (zero production). Sixteen explicitly overcounts meter/readiness, independent census, observer state/callback/handle, source-mode/session/source-wrapper residues, scalar snapshots, moves/rebinding and rejection temporaries. Shared Rc handles do not duplicate their semantic payload; no number-of-observer-clones multiplier is needed. Diagnostics are excluded by P15.2. The source/StructureGraph containers do not add records beyond the prescribed source-record census S; this is the canonical authority metric, not a bound on all source-memory contents.

Thus the declared interval admits the conditional composition

`S+R_old+R_new+16+z + max(U_F, f+U_Fv, f+6+U_W, f+r_W, r_W+U_I, r_W)`.

The six is the established default spec allowance. R_old/R_new are sibling's inclusive V4 resident bounds, not silently zero: mono_cat_phase:168–203 preserves supplied topology; P:5330 retains the original while installing a rebuilt topology. Pre-admission V4-build workspace and later witness/commit beginning5520 remain outside this theorem.

Source dimensions are mathematically obtainable from existing input fields. Source-context imports/unit identities are private fields, so exposing their counts to a future P preflight requires an accessor/in-module computation. The A Q seed still needs its separately justified checked pre-entry computation. No dimension provisioning, overflow/rejection policy, admission prediction, limit change or readiness substitution is implemented or approved here.
