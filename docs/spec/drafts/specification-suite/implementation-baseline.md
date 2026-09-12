# Implementation baseline — a bounded source account

Descriptive implementation account, revised for `suite-pilot-2026-09-09.2`. The original 9 September implementation snapshot is retained; the decisive source bytes still match it. No builds, compiler tests or source examples were executed for this documentation revision.

The inspected public source driver declares a route that attempts to produce an `EffectAuditedCompilation`. The production path requesting LIR deliberately stops with `UsageLinearityAuditUnavailable`. Existing physical/backend mechanisms therefore do not establish a runnable public Foundation release.

## Exact source, not just a commit

Repository: `C:\Users\gregg\Loom-release-repair`; branch `codex/w1-cm-t-r2`; HEAD `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16`. The worktree was already dirty. Its starting inventory contains 628 existing tracked/untracked files and nine already-missing tracked paths. The index SHA-256 is `f8893fb43c825b863c6007a93b83cb0c0add3ced8449d01f9c689fab98bf72cd`.

`baseline-source-inventory.json` preserves that entire starting inventory, including null entries for pre-existing deletions. Its entries identify a snapshot, not an assertion that every file was inspected. `suite-manifest.json` separately names the decisive source files below and the governing documentary closure. This baseline concerns those exact dirty bytes; it is not automatically applicable to a clean checkout of HEAD.

## One observed source journey

`Linker::link_effect_audited` calls `link_unclassified`, which loads the source/module graph and then `finish_unclassified`. The latter invokes match desugaring, binding, flow analysis, tail-call detection, categorical elaboration and monomorphization. The audit driver then performs evidence validation, semantic-signature derivation, callable materialization, operational preparation/resolution, endpoint resolution and finalization.

```text
source file → Linker → raw monomorphized MonoCat
            → evidence validation → signature derivation
            → callable materialization → EffectAudit finalization
            → EffectAuditedCompilation

request for production LIR/JIT → UsageLinearityAuditUnavailable
```

This trace records calls present in the driver, not a fresh successful run through them. Parser and PCG internals were inspected only for the bounded walk below, not exhaustively audited. `EffectAuditedCompilation` is the inspected driver's target-independent endpoint, **not** the target's final semantic boundary: the target still requires UsageLinearityAudit before target binding.

## Five independent dimensions

Implementation, reachability, conformance assessment, execution/evidence, and independent review/adoption state are separate. The table records all five. For B01–B08 the present documentary source inspection has been checked, but fresh independent implementation acceptance, enclosing gate completion and freeze state are **not assessed by this revision**. Existing historical decisions retain only their exact reviewed subject.

Line numbers are locators in the manifest-bound source, not substitutes for the file hash. Paths below are repository-relative.

| ID / surface | Implementation found | Public/canonical reachability | Conformance disposition | Evidence inspected | Independent review/adoption |
|---|---|---|---|---|---|
| B01 — source entry | `Linker::link_effect_audited`, `link_unclassified`, `finish_unclassified` exist | Public source route; explicit source-identity variant also exists | Source-level feature acceptance and full profile conformance not assessed | `src/compiler/linker.rs` lines 127–144, 177–231; `src/lib.rs` module export | Not newly assessed; documentary inspection only |
| B02 — audit driver | `EffectAuditPipeline::run` sequences validation, derivation, materialization and final audit | Public; reached from Linker and `CompilerPipeline::audit_effects` | Observed sequencing, not a proof of every pass invariant | `src/compiler/pipeline.rs` lines 201–250, 722–729 | Not newly assessed; documentary inspection only |
| B03 — downstream stop | Public `lower_to_lir`, `compile_to_backend_legal`, `compile_jit` methods exist | `lower_to_lir` returns the UsageLinearity-unavailable error after audit; both later methods transitively call it | Consistent with the existing stop contract; no Foundation, LIR or JIT completion claim | `src/compiler/pipeline.rs` lines 731–803; production authority §23, lines 1073–1078 | Not newly assessed; documentary inspection only |
| B04 — signature derivation | Public consuming `derive` builds signatures, validates postconditions and uses a certificate-gated publisher | Called by canonical audit driver | Mechanism present; all malformed-input or W1-SIG repair obligations not revalidated here | `src/compiler/semantic_signature.rs` lines 430–471 | Not newly assessed; documentary inspection only |
| B05 — alternate construction | Public `MonomorphizedMonoCatProgram::from_parts` packages raw input; monomorphizer also produces it | Can feed public validators/drivers without entering through the source Linker | Raw construction establishes no evidence or semantic proof; broad caller completeness not claimed | `src/compiler/mono_cat_phase.rs` lines 82–96, 114–195; `src/compiler/monomorphization.rs` signature; `src/compiler/evidence.rs` validation entry | Not newly assessed; documentary inspection only |
| B06 — hand-authored typed fixtures | `validate_existing` and fixture publication exist behind `cfg(test)`; publisher is crate-private and certificate-gated | In-crate test route, not a production alternative to `derive` | Relevant Q2 boundary is sealed in inspected declarations; no fresh negative downstream-client compilation test | `src/compiler/semantic_signature.rs` lines 474–484; `src/compiler/mono_cat_phase.rs` lines 169–178 | Not newly assessed; documentary inspection only |
| B07 — topology versions | Production materialization calls `build_topology`; governing authority classifies production topology as V4. Named V5 shadow/round-trip helpers are `cfg(test)` | Observed production `run` follows that V4 route; named V5 helpers are test-only | No production V5 cutover asserted; private V5 implementation extent not audited | `src/compiler/callable_materialization.rs` lines 24–40, 254–266; existing production authority and I2-P-A review record | Not newly assessed; documentary inspection only |
| B08 — backend bypass/regression routes | Legacy Linker lowering and `BackendRegressionPipeline` methods exist | Named routes are crate-private and test-only; `backend_regression` module is `cfg(test)` | These routes are not public source-release evidence; public consumer methods also exist as recorded in B03 | `src/compiler/linker.rs` lines 147–175; `src/compiler/pipeline.rs` lines 741–777, 806–849; `src/compiler/mod.rs` lines 12–13 | Not newly assessed; documentary inspection only |

Supporting authority: [production-shaped V5/private authority](../../../compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md) and [I2-P-A implementation review input](../../../audits/USAGE_LINEARITY_CM_I2_P_A_R1_IMPLEMENTATION_REVIEW_INPUT.md). Their historical test reports are not rerun results. This account neither reopens an accepted repair nor declares its enclosing gate complete.

## What remains unknown

This batch does not assess complete primitive behavior, whole-repository public API closure, all callers of every constructor, accepted source grammar, local-algebra implementation, generic instantiation coverage, release performance or end-to-end interpreter/JIT equivalence. A named LoomLab Rust example was inspected as a possible illustration, but is not a `.loom` source journey and was not used as one.

There are no executed examples in the pilot. Expected F05 and checked-arithmetic outcomes come from the governing contracts, not this source inspection. A future execution increment should run this fixture or another owner-selected supported source program through the canonical entry and state its exact observed stopping point. It must not route around the missing UsageLinearity boundary to produce a favorable demonstration.

## A concrete source walk: `double_plus_one`

The existing fixture `tests/fixtures/lir/double_plus_one.loom` contains:

```text
fn{double_plus_one, {x},
    add{mul{x, 2}, 1}}
```

This is example cluster `EX-SOURCE-BINDING`. The following is a static trace of the named source, not a recorded successful compilation.

1. `Parser::parse_to_pcg_instance` constructs generic structural applications for the outer `fn` and nested `add`/`mul`. Parsing preserves the source form; declaration and primitive meanings are established later (`src/parser/parser.rs`, structural application parsing around lines 508–559).
2. `BindingResolver::resolve` predeclares `double_plus_one`, creates a binder for parameter `x`, and resolves the body's `x` occurrence to that binder. `resolve_intrinsic` maps plain `add` and `mul` to the checked families (`src/pcg/phases/binding.rs`, lines 41–78, 92–127, 215–225, 331–380).
3. Categorical elaboration translates those intrinsics to `add_checked` and `mul_checked`, composing the nested applications; monomorphization resolves their exact `I64AddChecked` and `I64MulChecked` identities. The mathematical shorthand `2x + 1` describes the successful checked result, not wrapping behavior (`src/compiler/categorical_elaboration.rs`, intrinsic handling around lines 987–997; `src/compiler/monomorphization.rs`, primitive handling around lines 212–216; `src/pcg/primitive.rs`).
4. The current representation of the named function includes a curried callable helper and a named initializer. Signature constraints require I64 arguments/results for these arithmetic operations; source-semantic `I64 → I64` describes the callable, while the initializer constructs the closure. No concrete allocated IDs, canonical bytes or observed output artifact are asserted (`src/compiler/monomorphization.rs`, lines 42–104, 230–249; `src/compiler/semantic_signature.rs`, lines 1318–1357 and callable signature derivation).
5. The canonical Linker passes the raw result to evidence validation, signature derivation, materialization and EffectAudit. If those succeed, production lowering still reaches `UsageLinearityAuditUnavailable` before LIR. This source trace does not establish that this particular fixture completed every preceding phase.

The default `link_effect_audited` entry does not attach the opt-in logical-source declaration manifest. `link_effect_audited_with_source_identity` is the separate entry requiring that context (`src/compiler/linker.rs`, lines 127–144). Therefore this trace must not invent stable source-declaration identity bytes from the filename or display name.

No direct fixture reference was found in the two inspected test files `pipeline.rs` and `semantic_signature.rs`. That bounded search does not mean the fixture has no tests elsewhere. No historical PASS label is transferred to this source walk.

For this walk the five dimensions are: implementation **source present**; reachability **driver route inspected, this run unobserved**; conformance **not assessed**; execution evidence **not run**; independent implementation review/adoption **not newly established**. The [transition account](transition-map.md) uses those distinctions when discussing future implementation choices.
