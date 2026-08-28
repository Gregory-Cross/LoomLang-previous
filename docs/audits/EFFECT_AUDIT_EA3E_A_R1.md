# EffectAudit EA-3E-A Bounded Source-Coordinate Correction

Status: canonical source-coordinate tag gate passed

Starting conformance HEAD: `05093894896d98558dd9b4db1630620b3a0d1bb5`

Correction commit: `52ff4bd` — Canonicalize EA-3E-A source coordinates

Normative contract: `docs/compiler/EFFECT_AUDIT_EA3E_ENDPOINT_REFINEMENT.md`

## Trigger

The pre-tag adversarial review required direct proof that canonical endpoint,
conclusion, support, and proof bytes do not serialize snapshot-local IDs or
allocation ordinals. Inspection found that the original production coordinate
encoder serialized:

```text
compact source identity
+ endpoint-kind tag
+ raw current-artifact ordinal
```

The source prefix scoped the ordinal but did not make it a canonical semantic
coordinate. This concrete failure of the tag gate justified one bounded
identity correction. The endpoint fact algebra, support rules, proof normal
form, minimization order, production profile, and zero-witness path were not
reopened.

## Correction

`CurrentArtifactEndpointIndex` now retains typed local IDs solely for lookup in
the exact retained snapshot. Stable coordinate bytes are built separately from:

- canonical definition identity;
- canonical definition-root-relative expression paths;
- ordered `Seq` child positions and exact choice-arm identities;
- exact invocation owner and structural occurrence path;
- exact Iterate step occurrence and relative path; and
- exact control occurrence, control kind, callback component path, and
  canonical protocol identity.

Definition identities and completed coordinates are canonically sorted.
Duplicate stable identities or coordinates fail closed with
`DuplicateStableEndpointCoordinate`. Iterative path construction retains every
path to shared expressions and rejects incomplete local-to-stable coverage.

Raw `DefId`, `MonoCatId`, `ResolvedOperationalExprId`,
`ResolvedControlEquationId`, `OperationalSccId`, arena insertion ordinal, and
map iteration ordinal do not enter the stable encodings.

## Mandatory equivalence evidence

`ea3e_a_088_canonical_endpoint_authority_ignores_local_allocation_order`:

1. constructs two equal source artifacts with reversed definition and MonoCat
   allocation;
2. proves the selected `DefId` and `MonoCatId` values differ;
3. applies a complete reference-preserving renumbering to the resolved
   expression arena and proves the selected resolved ID differs;
4. requires equal stable source and endpoint coordinate bytes;
5. requires equal `EndpointConclusionKey` bytes;
6. requires equal support-edge and complete support-graph bytes;
7. requires equal selected rooted proof bytes and proof rank; and
8. requires a stable-path change to change conclusion bytes.

`ea3e_a_089_control_and_scc_local_ids_are_private_indexes_only` independently
renumbers the control-equation and SCC-local identities in complete controlled
snapshots and requires unchanged source and endpoint coordinate bytes.

Negative sensitivity remains independently covered by:

- 010: fatal payload changes conclusion identity;
- 012: control outcome changes conclusion identity;
- 071: exact source semantic content changes source identity; and
- 088: stable occurrence/path changes conclusion identity.

## Validation

Environment:

```text
toolchain = stable-x86_64-pc-windows-msvc
CARGO_TARGET_DIR = C:\Users\gregg\Loom-target-compiler-msvc
CARGO_BUILD_JOBS = 2
```

| Command | Result |
| --- | --- |
| focused `effect_endpoint::tests` (serial) | 89 passed; 0 failed |
| `effect_resolution` (serial) | 168 passed; 0 failed |
| default library | 788 passed; 0 failed |
| all-feature library | 1,184 passed; 0 failed |
| all targets | 788 library; 1 binary; 7 characterization; 24 LIR golden; 67 native-JIT; 2 negative-ABI; 4 storage-legalization passed |
| `cargo check --all-features -j 2` | passed; established warnings only |
| formatting and whitespace | passed |
| specification manifest | passed |

## Boundary disposition

The correction remains private EA-3E-A machinery. It creates no partial or
final EA-3E typestate, no production endpoint witness, no source-wide
propagation, no use-applicability authority, and no downstream consumer.

`TARGET-PIPE-008` remains `PARTIAL_CURRENT_IMPLEMENTATION`. EA-3E-B was not
started.
