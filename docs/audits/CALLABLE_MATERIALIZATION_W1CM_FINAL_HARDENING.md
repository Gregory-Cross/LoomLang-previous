# W1-CM Final Authority Hardening

Status: historical final-hardening checkpoint for the base W1-CM pass.

The base authority remains valid, but its claim to be the final W1-CM boundary
is superseded by the contract-only W1-CM-T traversal-candidate recovery
checkpoint derived at EA-3C-R1. The historical validation record below is not
rewritten as W1-CM-T implementation evidence.

## Corrections

- Removed production reconstruction of capture ordinals from captured
  `BoundId` ordering. Every Curry capture now requires elaboration-issued
  `CaptureSourceAuthority`.
- Replaced helper-global ordinal matching with relative capture authority.
  `LocalLexicalBinder` and `CurrentEnvironmentSlot` remain distinct even when
  their numeric ordinals coincide. Ultimate roots belong to W1-UL.
- Added one shared, immutable `StructuralOccurrenceIndex` for every reachable
  executable node. Construction, invocation, iteration, and callable-value
  encoding consume the same occurrence authority.
- Added a deterministic 65,536-occurrence compilation budget.
- Defined callable protocols as structural interfaces rather than owner-name
  tuples. Definition provenance remains independently authoritative.
- Excluded arena-local `SourceAnchor::Derived.old_id` from canonical identity;
  the derivation rule remains semantic input and `old_id` remains diagnostic.

## Crucibles

Focused tests cover missing capture authority, same-number local/environment
capture sources, shared Curry and Iterate nodes, structural protocol sharing,
derived-anchor arena perturbation, and occurrence-budget rejection. Existing
call, SCC, flow-association, topology-reconstruction, and fail-closed tests
remain mandatory.

## W1-EA entry rule

W1-EA must consume the published occurrence index and SCC completeness. Open
indirect calls without an explicit bound receive an unknown/maximal
conservative summary. Recursive and iterative summaries remain finite symbolic
expressions; the legacy W1-SIG effect field is only a compatibility constraint.

## Validation

- focused W1-CM: 23 passed;
- default library: 358 passed;
- all-feature library: 754 passed;
- LIR golden: 24 passed;
- native JIT: 67 passed;
- specification manifest, formatting, and diff checks: passed.
