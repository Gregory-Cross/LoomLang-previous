# W1-CM Consolidation Audit

Status: implementation hardening after adversarial review; W1-EA remains gated
on this checkpoint.

## Implemented repairs

| Finding | Disposition |
| --- | --- |
| Static callable name re-resolution | Removed. Binding predeclares top-level declarations; elaboration and monomorphization carry the exact target identity. |
| Canonical capture omitted binder identity | Repaired. Elaboration supplies owner-relative lexical ordinals; canonical topology encodes them and multi-hop parent-environment lineage. |
| Generated helper name collisions | Repaired. Generated identity uses canonical owner identity, construction-site path, helper role, protocol, and arity; display helper names are excluded. |
| Source definition collision | Repaired for current authority. Source provenance plus declaration name/kind/arity distinguish declarations; identical display names at distinct origins remain distinct. |
| Flattened product flow | Replaced with association-preserving `SemanticFlowTree`. |
| Open indirect SCCs | Marked `ContainsOpenIndirect`; no closed-recursion claim is inferred. |
| CurrentClosure self-authorization | Removed. Only explicit Fix or elaborator-authorized recursive Curry sites may authorize it. |
| Iterate-step calls | Proven by regression to enter the single reachable-node traversal and SCC graph. |
| Nested-helper capture DFS | Proven definition-local; helper `DefId` boundaries are not traversed as child nodes. |
| Direct static closure-helper call | Rejected in the current ABI profile because no explicit environment operand exists. |
| Capture-flow bounded exit | Fails closed if monotone refinement does not converge. |
| Topology preservation mutation | Replaced with read-only reconstruction followed by publication only after exact comparison. |
| Shared DAG call node | Call topology now preserves every structural occurrence path; W1-EA must treat those paths as distinct executions. |
| Rust enum discriminants | Replaced by explicit versioned canonical tags. |

## Deliberately rejected proposals

`SemanticObject::Unit` was not changed to zero semantic leaves. A value of Unit
is a semantic argument even when it occupies zero physical payload components.
The actual association defect was fixed by eliminating flat leaf-flow inference.

Start/end sentinel bytes were not added to canonical records. Fixed field order,
fixed-width primitives, explicit sequence lengths, and nested byte lengths are
already unambiguous. Manual enum tags address the actual versioning hazard.

Captured Fix/Uncurry support was not fabricated. Their present syntax carries no
capture/environment-source authority; any helper capture access fails closed.

## Remaining phase-owned work

- W1-EA owns finite symbolic operational effect/failure/resource summaries. The
  W1-SIG effect field is a pre-audit compatibility constraint, not the final
  operational authority.
- W1-UL owns exact duplicability, discardability, escape, alias, and usage-root
  results. W1-CM publishes only conservative interface requirements and capture
  topology.
- A future callable profile may add explicit environment authority for direct
  closure-helper calls and captured Fix/Uncurry. It must not infer ambient state.
- Cross-machine source identity ultimately requires a stable source-artifact key
  from the module/import contract. Current topology distinguishes exact linked
  source provenance; it does not claim path-remapped build reproducibility.

## Freeze condition

W1-CM may freeze when focused, default, all-feature, LIR-golden, native-JIT,
format, conformance, and diff checks pass without snapshot updates. W1-EA must
consume structural occurrence paths and must not collapse call sites by
`MonoCatId`.
