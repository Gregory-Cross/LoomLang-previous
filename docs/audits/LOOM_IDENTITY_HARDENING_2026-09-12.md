# Bounded intrinsic, certificate and source-binding hardening

September 12, 2026. **Implemented and focused-checked**, not independent
completion acceptance, a production phase advance or a release claim.
The [live roadmap](../roadmaps/LOOM_NEAR_TERM_EXECUTION_STATUS.md) owns scheduling;
[CM](CALLABLE_MATERIALIZATION_W1CM.md), EA and applicable capacity retain their
own completion boundaries. Earlier accepted repair subjects remain unchanged.

## Implemented scope

- The 25 supported scalar HIR intrinsics now elaborate to a typed
  `CatNode::ResolvedPrimitive` carrying `PrimitiveId` and semantic arity.
  Monomorphization copies that identity instead of reconstructing it from a name.
  Seven unsupported HIR cases retain their existing legacy spelling, arity and
  reachable-only rejection; Inl/Inr remain structural. Constructor/legacy
  `CatNode::Primitive` callers retain the existing name resolver. This is not
  complete removal of names, a HIR serialization change or a new numeric policy.
- Scheduling certificate validation now compares the supplied associativity-law
  identity with its selected evidence. The regression accepts the valid
  certificate, changes only that field, requires `EvidenceOrPolicyMismatch`,
  then restores the original field and requires success. Existing law producers
  and their legacy naming remain a separate migration question.
- The optional `--source-binding` group in
  `tools/verify_loom_semantic_boundary.py` runs the actual textual
  Lexer/Parser/BindingResolver against two fixed fixtures. It observes the
  nested add/multiply edges and variable-to-parameter binding in
  `double_plus_one.loom`, and distinct parameter/occurrence IDs in two functions
  both using the spelling `x`. Local BoundIds are not persistent identities.

The adapter retains source, compiler, normal-library, probe, fixture, executable
and invocation bindings. Missing execution, malformed/duplicate/wrong/zero
observations, stale inputs and collapsed binders fail closed. Its optional
external target cache still invokes current-source offline/locked Cargo and
consumes the library that Cargo reports. The existing Q2 pair remains intact.
The observation receipt claims no conformance; documentary example and vector
registers are not silently promoted by these scoped executions.

Adding a public Rust enum variant can break downstream exhaustive matches.
Preserved legacy behavior inside this repository is not a promise of universal
external source-API compatibility. No ABI, backend behavior, hint policy,
fixture visibility, resource limit or production stopping point was changed.

## Verification and exact subjects

External task `hard0912` retains the source inventories, complete commands,
stdout/stderr, identified executables, frozen postimages and source reviews.
Preparation began from commit `4fcd3e18819a3b45e1ab92ce9bf943cbee7d1d16` plus
the pending project work. The preimage inventory was
`b4f91146a6fb11d72a4df3598c8c638bfacefb8f106578f323bdcb35ff57e571`.
The eight-file installed code/tooling subject, before later documentary edits,
is `3d2e9b1551bb67725e4c21e5ee139561a8a8a859f91567093c7b26fb5496506c`.
The four Rust postimages in the retained test build are byte-identical to the
installed ones; its separate build-root inventory is retained explicitly.

| Check | Observed result and limit |
|---|---|
| Selected library tests | 133 default and 148 all-feature invocations passed; 281 total, with no ignored tests in these selections. Includes all seven new regressions, literal independent intrinsic expectations, legacy reachability/arity cases, CM and production-stop controls |
| Wrong-law mutation | Removing only the new field comparison makes the exact regression fail: actual `Ok(())` versus expected `EvidenceOrPolicyMismatch`. The mutation is external and was not installed |
| Binding harness regressions | 21 Python tests passed: 10 retained Q2 tests and 11 new observation/cache/lifecycle tests |
| Normal-library Q2 controls | Both default/all-feature pairs passed: absence-specific E0425 negative and executed canonical derive-to-CM positive |
| Normal-library source binding | Both cases in both configurations completed; four exact observations, not general source or downstream-phase coverage |

The selected Rust commands build default/all-feature library test binaries but
do not run the full suites. The normal probes separately build ordinary libraries.
Full owning matrices remain **deferred, not waived**, under the selected focused
development procedure. This checkpoint does not declare W1-CM, W1-EA, V5,
UsageLinearity or public conformance complete.

| Retained receipt within `hard0912` | SHA-256 |
|---|---|
| `checks/rust-r1/summary.json` | `7c6564ae7cd5f08d086109302e6b3f4cdfcfb6ef4ef5206004cb2cc3eb979b0d` |
| `checks/mutant-r1/summary.json` | `48a7a02fb2f950d596e803bec544d19b087ea6c991ff8f9236cf19a676d61c33` |
| `checks/normal-r1/receipt.json` | `7d7f3701ce0f35489b5076fded841d10a7811fc942e9c284676d2ade71952599` |
| `checks/normal-r1/source-binding-receipt.json` | `0ab0dc007bb4730571bd809cc3ab1453f13008a990348190529280f1e8cd8428` |

Initial wrapper failures from a Windows text-decoding mismatch and its dependent
missing selection file occurred before Cargo began; their recovery is retained
separately, not counted as compiler test failures or successful executions.
Later documentary edits and Git checkpointing must not be relabeled as fresh
execution of these retained artifacts. Private logs and binaries remain outside
the source tree.
