# W0-D Primitive Semantics Inventory

## Current implementation at entry

| Layer | Observed authority | Discrepancy |
| --- | --- | --- |
| source registry | `PrimitiveId::from_source_name("add") -> I64Add` | spelling has no checked/wrapping identity |
| constant evaluator | global `IntegerSemantics::WrappingI64` | global mode can reinterpret generic IDs |
| typed e-graph | uses the shared wrapping evaluator | folding agrees with migration behavior only |
| SSA lowering | generic IDs become `IAdd`, `ISub`, `IMul`, `IDiv`, `IMod`; negation is zero-minus-value | LIR erases add/sub/mul/neg profile |
| LIR interpreter | add/sub/mul use wrapping evaluator; div is status-partial | agrees with migration behavior, not target default |
| native JIT | Cranelift `iadd`, `isub`, `imul`; guarded signed divide/remainder | add/sub/mul wrap; profile is not encoded |
| evidence/models | additive/multiplicative models use generic add/mul IDs | changing generic IDs to checked would make laws unsound |
| reassociation | validates `WrapModulo2N` but accepts generic `I64Add`/`I64Mul` | identity and operational evidence can disagree |
| target identity | `MigrationWrappingI64FloatUnsupportedV1` | honestly versioned by W0-RT0, pending replacement |

## Required repair character

This is a semantic identity migration, not a local overflow check. All tiers
must change together under the checkpoints in
`docs/compiler/PRIMITIVE_SEMANTICS_AND_STATUS_SPEC.md`. Existing raw LIR and
model fixtures must be assigned explicit intended identities; they cannot gain
checked or wrapping meaning by omission.

The umbrella v0.3.2 target is not contradicted. The source inventory confirms
the exact migration defect that W0-D was created to repair.
