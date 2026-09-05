# UL-CM-I2-P-A-C1 Contract Correction and Review Input

Status: bounded documentation-only correction approved and frozen after two
favorable adversarial reviews. Exactly one private I2-P-A implementation
checkpoint is authorized; production V5 publication, I3-A, UsageLinearity,
target, and backend work remain unauthorized.

## 1. Authority and lineage

| Item | Authority |
| --- | --- |
| Approved C2 umbrella | `docs/compiler/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md` |
| Initial I2-P-A contract commit | `103dd4662ba6a8c798b0ed221c28575a071d0568` |
| Corrected contract | `docs/compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md` |
| Initial review input | `docs/audits/USAGE_LINEARITY_CM_I2_P_A_CONTRACT_REVIEW_INPUT.md` |
| Frozen I2B-D authority | `e330ae2e28f7c79ee0d11447f7eb4f3ebaae15a7` / `loom-v0.3.2-ul-cm-i2b-d` |
| Frozen I2B-D-R3 source | `153872cfe63d703a75f664dc4e3ba2a022da4b6c` |

The first adversarial review approved the exact/behavior witness architecture
but required one bounded C1 for three contract defects:

```text
two stated owners for frozen I2B-D adjuncts;
independent reconstruction described on both sides of commit;
self-referential readiness and undefined peak-live accounting.
```

It also requested exclusive-bound candidate ordinal notation and five focused
implementation crucibles. C1 makes only those corrections.

## 2. Correction 1: exact single-owner partition

The candidate ownership graph is now unambiguous:

```text
SealedEligibleCallableTopologyV5AuthorityV1
    solely owns successful semantic source:
        nineteen-family core
        eligibility profile
        successful topology identity

PrivateI2paValidationAdjunctsV1
    solely owns validation authority:
        frozen I2B-D derived indexes
        frozen I2B-D readiness
        frozen I2B-D reconstruction report and witness
        frozen I2B-D V4 correspondence report
        I2-P-A derived indexes
        I2-P-A readiness
        I2-P-A reconstruction witness
```

The private candidate jointly owns those two disjoint fields. An identity
commitment to a witness or report is not a second owner of the record. The
semantic-source wrapper no longer claims frozen adjunct ownership.

After validation, the one complete frozen outcome is destructured by move:
semantic fields enter the sealed source, while native adjuncts,
reconstruction, and V4 correspondence enter the validation wrapper. The
original outcome wrappers cease to exist; cloning, shared ownership, and raw
parts are forbidden.

The rejection path continues to use a private sum-eliminated Blocked wrapper.
It cannot contain an Eligible outcome and has no new semantic identity.

### Review challenge

Find any frozen I2B-D adjunct that is still assigned to two owning fields, or
any required predecessor record that now has no owner.

## 3. Correction 2: reconstruction is entirely precommit

Section 18 now freezes this order:

```text
one authoritative frozen derivation
    -> proposed exact witness
    -> proposed behavior witness
    -> proposed source/behavior binding
    -> proposed derived indexes
    -> independent reconstruction and expected readiness
    -> deterministic readiness finalization and comparison
    -> prepared-token seal
    -> operationally infallible commit
```

Independent reconstruction borrows session-owned provisional authority. No
committed candidate exists while it runs. Its input is the original program,
sealed Eligible semantic source, proposed witnesses/binding/indexes, and the
sole-owned frozen I2B-D adjuncts and V4 report.

No fallible validation, reconstruction, hashing, collision check, resource
check, readiness check, or canonical comparison may occur after token sealing.
A post-commit debug assertion is allowed only when it cannot allocate, reject
authority, or mutate ownership or accounting.

### Review challenge

Find any normative path on which the prepared token or candidate exists before
a recoverable semantic or resource failure can occur.

## 4. Correction 3: nonrecursive readiness finalization

The V1 readiness payload is fixed:

```text
u32 schema + 16 * u64 counters = 132 canonical payload bytes
```

After semantic work and independent expected-record reconstruction, terminal
readiness finalization precharges:

```text
canonical output bytes:          +132
independent reconstruction work: +133
aggregate work:                  +266
live-authority census:           +1 readiness record
```

The `266` aggregate units are:

```text
1 readiness record construction, including identity mint/collision action
132 canonical payload writes
1 typed-domain comparison
132 complete payload-byte comparisons
```

The domain is digest input and not part of canonical payload bytes. Once the
checked precharge and liveness census succeed, the terminal meter snapshot is
frozen. Readiness encoding, minting, collision checking, and comparison execute
that already-precharged plan and do not mutate the meter.

Independent reconstruction computes the same terminal snapshot without reading
stored readiness counters. Omitted, repeated, or altered precharge cannot be
accepted by reminting a readiness record.

### Review challenge

Find a byte write, reconstruction comparison, retained readiness record, or
aggregate unit created by readiness sealing that is absent from the precharge,
or a rule that requires re-encoding the counters after sealing.

## 5. Correction 4: deterministic peak-live authority

`peak_live_authority_records` is now a canonical stage-bound upper bound, not an
observed allocator peak. The contract defines which logical records count and
which embedded identities, buffers, containers, borrowed views, counters, and
diagnostics do not.

Internal, external, and open SCC-reference elements are logical authority
records and participate individually in the census.

The peak is the maximum complete census over eleven fixed boundaries:

```text
session/source
frozen derivation
sum-eliminated source and adjuncts
exact witness
behavior witness
binding
I2-P-A indexes
independent reconstruction maximum
terminal validation/readiness
prepared token
committed candidate
```

Independently reconstructed records count separately while retained. Additional
simultaneously owned implementation records must be added to the applicable
boundary. Traversal and allocation order cannot change the census. Moving the
prepared token into the candidate replaces one wrapper with one wrapper and
leaves live count unchanged.

### Review challenge

Find a counted logical record with no census rule, an uncounted duplicate owner,
or an allocation/worklist perturbation that changes the canonical stage-bound
maximum.

## 6. Correction 5: candidate ordinals

The ambiguous notation `0..n` is removed. Closed-candidate arms now require:

```text
0 <= ordinal < candidate_count
```

The upper bound is exclusive and every ordinal occurs exactly once. Missing,
duplicate, terminal (`ordinal == candidate_count`), or reordered arms reject.

## 7. Added implementation crucibles

C1 adds five explicit future tests:

1. source/type guards prove exactly one owner for every frozen I2B-D adjunct;
2. final reconstruction mismatch returns the original source before token seal;
3. source guards prove commit invokes no fallible or allocating authority;
4. readiness fixed precharge closes exactly and under-limit/tamper cases reject;
5. peak-live census is deterministic, unchanged by commit, bounded, and
   stack-safe on late failure.

The original 28 cases remain. These additions bring the contract matrix to 33
future implementation crucibles. C1 adds no executable test because Rust
implementation remains unauthorized.

## 8. What C1 does not change

C1 does not alter:

```text
the frozen I2B-D nineteen-family source grammar;
the successful topology identity;
the exact-source witness grammar;
the behavior-only witness grammar;
the source/behavior binding grammar;
the seven call kinds or three relation domains;
the complete owner universe;
the aggregate/local EffectAudit architecture in the C2 umbrella;
production CallableTopology V4 or EffectAudit V4;
the UsageLinearityAuditUnavailable cutoff;
target or backend authority.
```

No new outer candidate semantic identity is introduced. EffectAudit local
behavior slices remain later I3 work.

## 9. Exact review question

Does the C1-corrected contract now make its ownership graph and
resource-finalization graph as acyclic and determinate as its semantic identity
graph, without authorizing production use?

Review should return one of:

```text
GO
    freeze UL-CM-I2-P-A-C1 and authorize one bounded private I2-P-A
    implementation checkpoint only

GO WITH BOUNDED CONTRACT CORRECTIONS
    amend documentation only; do not add Rust

STOP
    identify a concrete remaining identity, ownership, reconstruction,
    readiness, resource, atomicity, or authority contradiction
```

## 10. Current disposition

```text
UL-CM-I2-P / I3-CUTOVER umbrella:     APPROVED / FROZEN
UL-CM-I2-P-A architecture:            APPROVED
UL-CM-I2-P-A-C1 exact contract:       APPROVED / FROZEN
UL-CM-I2-P-A Rust:                    AUTHORIZED PRIVATE ONLY
I3-A:                                 NOT AUTHORIZED
Production CallableTopology:          V4
Production EffectAudit:               V4-bound
UsageLinearity:                        NOT IMPLEMENTED
Target/backend phases:                 SEALED
```
