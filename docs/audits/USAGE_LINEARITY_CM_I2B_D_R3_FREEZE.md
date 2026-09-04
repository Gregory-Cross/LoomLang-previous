# UL-CM-I2B-D-R3 Freeze Record

Status: approved and frozen after immutable source-package review.

## Reviewed authority

| Item | Identity |
| --- | --- |
| Frozen I2B-D-C4 contract | `1ec873e` / `loom-v0.3.2-ul-cm-i2b-d-c4` |
| R3 source and crucibles | `153872cfe63d703a75f664dc4e3ba2a022da4b6c` |
| Source-bound execution record | `bfe465e232438a3b1442d1e5f74585c23e3efa9c` |
| Freeze tag | `loom-v0.3.2-ul-cm-i2b-d` |

The external R3 review used an immutable package containing all seven Rust
sources changed at `153872c`, the complete source patch, the Rust-only patch,
and the three review documents as committed at `bfe465e`. Mechanical package
verification proved that every extracted file matched its recorded Git blob,
the two patches were byte-identical, and the changed-path inventory contained
only the seven declared Rust paths.

The external reviewer inspected those sources and found no surviving
contradiction warranting R4. The reviewer did not rerun Cargo; the execution
evidence remains the source-bound record at `bfe465e` and the final freeze-gate
rerun performed before the annotated tag was created.

## Source-level verification

The bounded review approved:

1. call-site application authority independently preserved from source through
   categorical elaboration and monomorphization;
2. exact separation of caller-owned actual authority from callee-owned formal
   profiles;
3. complete C4 membership across the fixed nineteen-family semantic core;
4. independent family reconstruction rather than constructor self-agreement;
5. indexed, checked, and bounded semantic processing for the high-risk lookup,
   matching, sorting, encoding, reconstruction, and V4-comparison work;
6. behavior-only graph, iterative SCC, and condensation authority;
7. terminal, exact, bidirectional V4 correspondence after native V5 authority
   seals; and
8. the private/nonproduction firewall preserving production V4 and the
   structured `UsageLinearityAuditUnavailable` cutoff.

## Regression record

| Gate | Result |
| --- | --- |
| focused I2B-D | 33 passed |
| complete private I2B A-through-D | 69 passed |
| all targets | 1303 library + 1 binary + 2 negative-ABI passed |
| all features | 1701 library passed, 1 benchmark ignored; 1 binary + 2 negative-ABI + 11 doctests passed |
| all-feature check | passed; pre-existing warnings only |
| formatting | passed |
| specification manifest | passed |
| Git whitespace and source ancestry | passed |

## Frozen production boundary

```text
UL-CM-I2B-D-R3:                    APPROVED / FROZEN
Further I2B-D repair:              NOT WARRANTED
Private prospective V5 authority: COMPLETE

CallableTopology V5 publication:  NOT AUTHORIZED
EffectAudit V5 migration:         NOT AUTHORIZED
UsageLinearity:                    NOT IMPLEMENTED
Target/backend phases:            SEALED
```

Production remains:

```text
CallableTopology V4
    -> EffectAudit
    -> EffectAuditedCompilation
    -> UsageLinearityAuditUnavailable
```

## Next authorized checkpoint

The next work is documentation-only:

```text
UL-CM-I2-P / I3-CUTOVER
Atomic CallableTopology V5 and EffectAudit predecessor migration
```

That contract must distinguish an exact full-source witness from the
behavior-only authority used to derive EffectAudit equations:

```text
ExactCallableTopologyV5SourceWitness
    = complete successful V5 topology bytes

CallableBehaviorTopologyWitnessV5
    = behavior call occurrences, concrete/open call relations,
      language-call graph, SCC records, and condensation authority
```

The behavior witness excludes usage requirements, origin provenance, captures,
eligibility policy, and evidence. EffectAudit must bind its final source
identity to the complete witness while deriving operational graph and SCC
authority only from the behavior witness.

Production V5 publication and the EffectAudit predecessor migration must land
as one typestate cutover after private reconstruction and V4/V5 operational
equivalence. V4 then becomes regression-only. No production implementation is
authorized until that contract is frozen, and the cutover must stop before
UsageLinearity implementation.
