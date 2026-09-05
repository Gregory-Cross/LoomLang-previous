# UL-CM-I2-P-A Contract Review Input

Status: initial documentation-only review package. The first adversarial review
returned `GO WITH BOUNDED CONTRACT CORRECTIONS`; the corrected C1 package is
recorded in `docs/audits/USAGE_LINEARITY_CM_I2_P_A_C1.md`. No Rust
implementation, production V5 publication, EffectAudit migration,
UsageLinearity, target, or backend work is authorized by this record.

## 1. Review authority

| Item | Authority |
| --- | --- |
| Approved atomic-cutover umbrella | `docs/compiler/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER.md` |
| Umbrella C2 disposition | `docs/audits/USAGE_LINEARITY_CM_I2_P_I3_ATOMIC_CUTOVER_C2.md` |
| Contract under review | `docs/compiler/USAGE_LINEARITY_CM_I2_P_A_PRODUCTION_SHAPED_V5_AUTHORITY.md` |
| Contract entry commit | `26ae53f7f45eaca98d67c76235be7e993d21cb05` |
| Frozen private I2B-D authority | `e330ae2e28f7c79ee0d11447f7eb4f3ebaae15a7` / `loom-v0.3.2-ul-cm-i2b-d` |
| Frozen I2B-D-R3 implementation | `153872cfe63d703a75f664dc4e3ba2a022da4b6c` |

Owner direction froze the C2-corrected umbrella and authorized this contract
checkpoint only. The production pipeline remains V4-bound and stops at
`UsageLinearityAuditUnavailable`.

## 2. Exact review question

Does the proposed contract define one private, owning, production-shaped V5
candidate and an independently reconstructable exact/behavior witness pair
without:

```text
copying or reinterpreting frozen I2B-D semantic authority;
letting source/provenance fields contaminate behavior identity;
letting behavior-only identity replace exact-source continuity;
minting an unvalidated or caller-supplied proof state;
creating a production V5 consumer or a V4/V5 selection path;
weakening the UsageLinearity or physical-phase cutoff?
```

## 3. Source facts used by the contract

The contract was reconciled against the current frozen source, especially:

```text
src/compiler/callable_materialization/usage_linearity_handoff_v5.rs
src/compiler/callable_materialization/usage_linearity_handoff_v5/
    i2b_candidate_origin.rs
    i2b_subject_requirement.rs
    i2b_candidate_protocol_meet.rs
    i2b_candidate_protocol_meet/i2b_prospective_topology.rs
src/pcg/source_identity.rs
src/compiler/pipeline.rs
```

The source already provides:

- the exact nineteen-family prospective topology core with tags `1..=19`;
- `StableProspectiveCallableTopologyIdentityV5` under
  `LOOM\0CALLABLE_TOPOLOGY\0V5`;
- seven exact language-call kinds;
- separate concrete-direct, concrete-candidate, and open-dependency records;
- a complete source-owner universe, graph identity, source-owned SCC records,
  condensation authority, and final SCC authority;
- an `Eligible`/`Blocked` private outcome;
- derived indexes, readiness, reconstruction, and terminal V4 correspondence
  as nonsemantic adjunct authority;
- stable-identity collision checks that compare complete canonical bytes.

I2-P-A must consume these facts. It may not create a second topology grammar.

## 4. Proposed private transition

The only proposed entry is an owning private construction session:

```text
SemanticallyTypedMonoCatProgram
    -> derive frozen private I2B A-through-D once
    -> validate exact Eligible source
    -> construct exact-source witness
    -> project behavior-only witness
    -> bind exact source to behavior
    -> independently reconstruct all authority
    -> PreparedPrivateCallableMaterializedV5CommitV1
    -> infallible ownership move
    -> PrivateCallableMaterializedV5CandidateV1
```

Callers cannot supply a V5 outcome, witness, canonical bytes, index, or report.
All recoverable failure occurs before the prepared token and returns the exact
original semantically typed program. The prepared token is private, linear,
non-cloneable, and owns every field required for commit.

A rejection may retain only a private sum-eliminated `Blocked` wrapper. The
generic `Eligible`/`Blocked` outcome enum is forbidden in the rejection record,
so an Eligible authority is unrepresentable on a failure path. Independent
reconstruction remains validation of the single authoritative derivation; it
cannot publish or substitute a second candidate.

The committed candidate privately owns:

```text
the original SemanticallyTypedMonoCatProgram;
the sealed exact Eligible I2B-D semantic source;
the exact-source witness;
the behavior-only witness;
the source/behavior binding;
all validation adjuncts.
```

No outer candidate semantic identity is introduced.

## 5. New identity grammar

### Exact-source witness

```text
StableExactCallableTopologyV5SourceWitnessIdentityV1
domain = LOOM\0EXACT_CALLABLE_TOPOLOGY_V5_SOURCE_WITNESS\0V1

payload:
    u32 witness schema = 1
    u32 source topology schema = 5
    u8 successful variant = 1 (Eligible)
    bytes(exact StableProspectiveCallableTopologyIdentityV5 bytes)
```

It retains exact source continuity without storing a second caller-authored
copy of source bytes. Deep validation reconstructs the retained source identity
from the eligibility profile and frozen nineteen-family core.

### Behavior-only witness

```text
StableCallableBehaviorTopologyWitnessIdentityV1
domain = LOOM\0CALLABLE_BEHAVIOR_TOPOLOGY_WITNESS\0V1
```

Its fixed section order is:

| Tag | Authority |
| ---: | --- |
| `0x01` | complete stable owner universe |
| `0x02` | call occurrences |
| `0x03` | concrete direct relations |
| `0x04` | concrete candidate relations |
| `0x05` | open dependencies |
| `0x06` | Iterate records |
| `0x07` | graph authority |
| `0x08` | source-owned SCC records |
| `0x09` | condensation authority |
| `0x0A` | complete SCC authority |

Detailed and aggregate sections are intentional coherence commitments.
Validation rederives sections `0x07..=0x0A` from `0x01..=0x06`.

The behavior witness excludes candidate origins, usage authority, capture
provenance, declaration/rule registries, eligibility, blockers, validation
evidence, local IDs, pointers, and display-only diagnostics.

### Exact/behavior binding

```text
StableCallableSourceBehaviorBindingIdentityV1
domain = LOOM\0CALLABLE_SOURCE_BEHAVIOR_BINDING\0V1

payload:
    u32 schema = 1
    bytes(exact-source witness identity)
    bytes(behavior-witness identity)
```

The binding prevents a behavior-equivalent projection from replacing the exact
source from which the private candidate was derived.

## 6. Call, relation, and path rules

The frozen call tags remain:

```text
1 ApplyStatic
2 TailCallToDefinition
3 TailSelfRecurrence
4 CurrentClosureInvocation
5 OrdinaryIndirectEval
6 OptionTraversalCallback
7 VectorTraversalCallback
```

Each occurrence has exactly one disposition: one direct relation, one or more
canonical candidate arms, or one open dependency. Candidate ordinals are dense;
relation classes cannot mix for one occurrence.

Call kinds `1..=5` require no callback path. Traversal kinds `6..=7` require
`Some(path)`. I2-P-A adds no nonempty-path rule: an empty component path is
accepted only when the frozen I2B-D occurrence rule constructs and validates
`Some(empty_path)`.

## 7. Derived authority and reconstruction

Derived indexes have their own nonsemantic typed identity and cover owners,
occurrences, each relation class, Iterate records, SCCs, owner-to-SCC, and
source-owner-to-occurrence mappings. They never enter source, behavior, binding,
graph, or SCC semantic identity.

The independent validator must not call authoritative projection, ordering,
index, witness, binding, or readiness constructors. It walks occurrences in a
different deterministic worklist order and reconstructs:

```text
the frozen exact Eligible source;
all seven call kinds and three relation classes;
the complete owner universe, including isolated definitions;
Iterate records;
graph, SCC records, condensation, and SCC authority;
all three new semantic identities;
all derived indexes;
readiness and peak-live counters;
the retained I2B-D reconstruction witness and V4 report.
```

Digest equality alone never establishes equality. Typed domains and complete
canonical bytes must also match.

## 8. Exact resource contract

The contract freezes sixteen counters and ceilings, including source records
and bytes, owners, occurrences, relation classes, Iterate records, nested path
components, SCC records and references, indexes, output bytes, ordering work,
reconstruction work, aggregate work, and peak-live authority.

Canonical ordering is precharged by:

```text
sort_work(0) = 0
sort_work(1) = 1
sort_work(n) = n * ceil(log2(n)) + n, n >= 2
```

All arithmetic and length conversion are checked before allocation or
publication. The proposed aggregate ceiling is `536_870_912`; the proposed
canonical-output ceiling is `134_217_728`. The source must independently satisfy
every frozen predecessor limit.

## 9. Failure and atomicity contract

Sixteen stable diagnostic stages cover source derivation through final commit
preparation. Failure injection at every stage must retain the original program
and publish no candidate, witness, binding, adjunct, EffectAudit,
UsageLinearity, or physical typestate.

Commit is an operationally infallible ownership move after all fallible work.
There is no valid intermediate state with duplicate source ownership, a witness
without its source, a binding without both witnesses, or a candidate without
validation adjuncts.

## 10. Privacy and non-authority

The proposed records remain inside the existing private
callable-materialization V5 module tree. Source-level guards must reject use by
the linker, pipeline, EffectAudit, target, representation, ownership, LIR,
backend, JIT, or public API modules.

This contract explicitly does not authorize:

```text
Rust implementation before contract acceptance;
production CallableTopology V5 publication;
an EffectAudit V5 predecessor adapter;
a fresh EffectAuditedProgramIdentity;
UsageLinearity;
target or backend work;
generic source syntax or monomorphization;
new source-language call kinds;
changes to V4 or frozen V5 bytes.
```

## 11. Required adversarial challenges

Review should try to find one concrete counterexample to each of these claims:

1. The exact witness binds the complete successful semantic source rather than
   merely a digest or behavior projection.
2. The behavior witness is transitively free of origin, usage, capture,
   eligibility, validation, and display authority.
3. Every isolated owner, occurrence, relation, Iterate record, and SCC is
   retained exactly once.
4. Detailed relation sections and aggregate graph/SCC identities cannot drift.
5. Parallel occurrences remain distinct while SCC adjacency may safely
   canonicalize source/target duplicates.
6. Callback-path presence follows the frozen occurrence rule exactly.
7. No aggregate SCC authority is used as source-owned local EffectAudit seed.
8. The binding joins exact and behavioral identity without creating a reverse
   dependency into frozen source bytes.
9. Resource accounting cannot undercharge nested encodings, sorting,
   reconstruction, or peak-live authority.
10. A blocked source cannot be filtered, weakened, retried, or published.
11. A recoverable failure cannot consume or strand the original typed program.
12. No private candidate can escape into the current production pipeline.

## 12. Requested disposition

```text
GO
    freeze this exact contract and authorize one bounded private
    UL-CM-I2-P-A implementation checkpoint

GO WITH BOUNDED CONTRACT CORRECTIONS
    amend documentation only; do not add Rust

STOP
    identify a concrete identity, ownership, reconstruction, resource,
    atomicity, privacy, or authority contradiction
```

Current disposition:

```text
UL-CM-I2-P / I3-CUTOVER umbrella:     APPROVED / FROZEN
UL-CM-I2-P-A contract:                APPROVED / FROZEN AT C1
UL-CM-I2-P-A Rust:                    AUTHORIZED PRIVATE ONLY
Production CallableTopology:          V4
Production EffectAudit:               V4-bound
EffectAudit V5 migration:             NOT AUTHORIZED
UsageLinearity:                        NOT IMPLEMENTED
Target/backend phases:                 SEALED
```
