# EffectAudit EA-3P-C2 Contract Reconciliation

Status: contract reconciliation complete; bounded EA-3P-A authority implemented

EA-3P-A implementation: `7f647c165009fac2bcdb324acafed3038a95dbf5`,
`3c3d50cdc68e83cb46243fbb6373108d7aab5cc9`

EA-3P-A conformance: `docs/audits/EFFECT_AUDIT_EA3P_A.md`

Starting authority: `55491ecd1a0c1593e0b2c21fb039eccee62fb932`

## Result

EA-3P-C2 preserves the approved owning-session, complete-scan, and two-route
architecture. It makes two bounded corrections:

1. genuine absence of an explicit operational contract yields maximal unknown,
   while any attempted explicit insertion with missing or invalid claim origin
   fails with a structured error and stores nothing; and
2. sealed EA-1 authority now binds both complete primitive facts and the
   exhaustive nonprimitive `MonoCatNode` local/composition semantics profile.

No production Rust, W1-CM V4, EA-3B V2, EA-3P implementation, EA-3D, EA-3E,
EA-4, or later phase was changed.

## Conformance-package discrepancy

The duplicate `TARGET-PIPE-008` row came from a stale uploaded review
attachment, not the live repository at `55491ecd`.

The live matrix was already correct and was not rewritten:

```text
path = docs/audits/LANGUAGE_COMPILER_CONFORMANCE_MATRIX.tsv
sha256 = c64f6fdcf2a19f4156d655d73bdaa886d4f26afe8ed17ef0fc7f150d6c199c05
columns = 13
data rows = 165
unique (specification_version, requirement_id) keys = 165
TARGET-PIPE-008 rows = 1
TARGET-PIPE-008 evidence commit = 1af3c00
```

The retained row identifies `1d31d26` in its notes as the EA-3B V2
implementation subcommit. `cargo xtask spec-check manifest` independently
proved that the matrix key set exactly equals the canonical requirement digest
key set: no duplicate, missing, or extra key exists.

## Final provenance rule

```text
no explicit insertion
    -> MaximalUnknown
    -> no stored record
    -> no synthetic bound ID

attempted explicit insertion with missing, malformed, noncanonical,
wrongly versioned, protocol-incompatible, or foreign-session origin
    -> structured rejection
    -> no stored record
    -> no maximal-unknown fallback
```

The stable claim-origin identity excludes artifact-local and process-local
coordinates. Its relation to the current `TopologyBoundProtocolRef` is
validated separately.

## Complete EA-1 authority

```text
SealedEa1LocalOperationalSemanticsAuthority
    = PrimitiveOperationalRegistryIdentity
    + LocalNodeSemanticsProfileIdentity
```

Each identity uses explicit versioned canonical bytes plus a collision-checked
fingerprint. The node profile exhaustively covers intrinsic facts,
`OperationalComposition`, evidence rejection, call/callable construction,
ownership bookkeeping, traversal, `Iterate`, and node-parameter
interpretation. EA-2, the bounds snapshot, and both route outputs bind the same
paired authority.

## Validation

| Check | Result |
| --- | --- |
| `cargo +stable-x86_64-pc-windows-msvc fmt --all -- --check` | passed |
| `cargo +stable-x86_64-pc-windows-msvc xtask spec-check manifest` | passed; exact canonical requirement key set |
| Matrix column check | 13 columns in header and every data row |
| Matrix key check | 165 rows, 165 unique keys, no duplicate |
| `TARGET-PIPE-008` check | exactly one row pinned to `1af3c00` |
| Evidence-path-at-commit check | all cited paths exist at `1af3c00` |
| Markdown fence check | balanced |
| `git diff --check` | passed |

## Deferred implementation sequence

The bounded implementation sequence is review structure, not new public
typestate authority:

```text
EA-3P-A  complete interpretation and contract authority
EA-3P-B  complete control inventory and Route B
EA-3P-C  Route A and final preparation conformance
```

EA-3P-A may introduce internal session/bounds machinery but must not publish a
pass-through compiler artifact. The only public phase result remains the final
`Ea3ResolutionOutcome` boundary completed in EA-3P-C.
