# UL-CM-HANDOFF-C1 Contract Reconciliation

Status: bounded docs-only correction accepted after one final
recursive-current correction recorded in
`USAGE_LINEARITY_CM_HANDOFF_C1_FINAL.md`.

Entry commit:

```text
52ba9d91437fd9eea004d58e5155774892ddc4ec
Specify the UsageLinearity CM handoff
```

No Rust source, EffectAudit semantics, UsageLinearity implementation, target,
roadmap, backend, or production pipeline behavior changed.

## Review disposition

The first handoff review returned:

```text
GO WITH BOUNDED CONTRACT CORRECTIONS
```

It accepted the producer census, pre-UL/post-UL phase ordering, removal of
construction captures from protocol shape, V4-to-V5 reconstruction, generated
ordinary-call rules, open-admission firewall, and immutable EffectAudit
lineage. It identified two blockers and two narrower ambiguities.

## C1 corrections incorporated

1. Extensional `CallableSemanticProtocolIdentity` is now distinct from
   `StableCallableProtocolDeclarationIdentity`.
2. Every V5 local protocol coordinate binds both exact stable declaration
   identity and semantic protocol identity. Raw local IDs remain lookup-only.
3. Candidate/protocol requirements, calls, traversals, open-admission
   authorities, and topology relations bind exact declaration identity.
4. Equal semantic and usage bytes never merge distinct declarations; ambiguous
   content-only lookup rejects.
5. One whole-domain parameter mode is replaced by a source-application-aware
   `SemanticParameterUsageProfileV1` containing ordered logical parameters.
6. Logical argument boundaries cannot be inferred by flattening a product.
   Zero arguments, one Unit argument, one product value, and multiple arguments
   remain distinguishable.
7. Parameter-profile meet requires exact application convention, logical arity,
   semantic objects, and elementwise V1 modes. Result mode remains one semantic
   codomain value and is not physical result flattening.
8. `NoCaptures`, `CapturedEnvironment`, and `Static` now have exact semantic
   definitions independent of physical closure layout.
9. `FixConstruction` and a `CurryConstruction` sealed as recursive are
   `CapturedEnvironment` because their construction-local recursive-current
   authority exists independently of ordinary logical capture count.
   `CurrentClosure` inherits the exact enclosing recursive-construction
   authority and mints no independent authority.
10. Candidate subject origins are the complete set proven able to reach one
    candidate arm at one exact callable-flow occurrence. Equal helper `DefId`
    elsewhere does not cause a program-global union; unavailable provenance
    becomes Open or unsupported. The subject binds the stable flow occurrence
    and candidate-arm ordinal, preventing cross-occurrence substitution.

## Preserved boundaries

- the UsageLinearity umbrella contract remains frozen;
- current blanket CM fields remain nonauthoritative;
- construction-local captures remain outside protocol compatibility;
- capability false remains “not guaranteed”;
- the reviewed V1 ordinary-call rule remains explicit generated authority;
- genuinely open runtime callable admission remains fail-closed;
- V4 artifacts remain immutable;
- implementation still requires new V5 CM authority and fresh EA-1 through
  EA-4 reconstruction;
- production remains stopped at `UsageLinearityAuditUnavailable`;
- no implementation is authorized.

## Validation

| Gate | Result |
|---|---|
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | passed |
| `cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest` | passed |
| conformance matrix structure | 165 rows, 165 unique keys, 13 columns |
| corrected evidence paths | all resolve |
| changed Markdown fences | balanced |
| docs-only production firewall | passed; no Rust or Cargo file changed |
| `git diff --check` | passed |

## Narrow review result

Two independent narrow reviews accepted clauses 1, 2, and 4 and required only
the construction-neutral recursive-current correction to clause 3 and crucible
59. That correction is complete. The reviewed package is retained at:

```text
docs/audits/USAGE_LINEARITY_CM_HANDOFF_C1_REVIEW_INPUT.md
```

The final disposition is recorded in
`docs/audits/USAGE_LINEARITY_CM_HANDOFF_C1_FINAL.md`. No broad handoff review is
required before a separately specified implementation checkpoint.
