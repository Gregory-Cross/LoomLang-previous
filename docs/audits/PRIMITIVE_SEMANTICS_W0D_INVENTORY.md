# W0-D Primitive Semantics Inventory

## Implementation at entry and reconciled disposition

| Layer | Entry observation | Reconciled authority |
| --- | --- | --- |
| source registry | generic `add` identity | unqualified arithmetic binds to checked identities; wrapping and saturating names are explicit |
| constant evaluator | global wrapping interpretation | exact primitive identity selects behavior under `IntegerSemantics::ExactI64` |
| typed e-graph | shared wrapping evaluator | shared exact evaluator; only explicit wrapping add/multiply are reassociation candidates |
| SSA lowering | generic arithmetic instructions | exact checked/wrapping/saturating LIR and validated shift instructions |
| LIR interpreter | implicit wrapping add/sub/mul | exact instruction behavior and structured checked failures |
| native JIT | implicit Cranelift wrapping operations | checked overflow CFG edges, exact wrapping/saturation, and validated shift counts |
| evidence/models | generic add/multiply identities | finite-word models and thunks bind explicit wrapping identities |
| reassociation | generic add/multiply accepted | only explicit wrapping add/multiply accepted; checked and saturating candidates fail closed |
| target identity | migration profile | `CheckedDefaultExplicitIntegerFamiliesV2` participates in exact native target identity |

## Required repair character

This is a semantic identity migration, not a local overflow check. All tiers
must change together under the checkpoints in
`docs/compiler/PRIMITIVE_SEMANTICS_AND_STATUS_SPEC.md`. Existing raw LIR and
model fixtures must be assigned explicit intended identities; they cannot gain
checked or wrapping meaning by omission.

The umbrella v0.3.2 target is not contradicted. W0-D repaired the migration
defect without weakening the finite-word evidence boundary or reinterpreting
legacy raw fixtures by omission.
