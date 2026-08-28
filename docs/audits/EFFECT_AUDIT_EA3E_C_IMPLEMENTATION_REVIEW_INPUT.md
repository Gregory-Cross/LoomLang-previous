# EA-3E-C Implementation Review Input

Implementation commits:

- `b7f1e69` — Publish provisional EA-3E ready authority
- `ce9b1c8` — Close EA-3E-C freeze verification gates

Starting B authority: `ce1026003fc5bf7548e7050ac23d54430954106c`
(`loom-v0.3.2-ea3e-b`)

Contract authority: `21ff863b42c771e665efd73ff20d7c430b939518`
(`loom-v0.3.2-ea3e-contract-c2`)

Primary implementation:
`src/compiler/effect_resolution/effect_endpoint/propagation/applicability.rs`

## Review verdict requested

Review whether EA-3E-C completely reconstructs the actual explicit-bound use
domain, maintains declaration/use bijection, derives proof-backed
applicability, replays all complete comparisons, reconstructs pending authority
without old-ID copying, preserves exact production identity, and exposes only
the sole provisional crate-private publication.

## 1. Sole production entry and publication

Source: `applicability.rs:421-480`

```rust
pub(crate) fn resolve_ea3e(
    input: super::super::super::Ea3dReadyOperationalProgram,
) -> Result<Ea3eReadyOperationalProgram, EndpointApplicabilityError> {
    let propagation = EndpointPropagationTransaction::production(
        input,
        EndpointAnalysisBudgets::default(),
        PropagationBudgets::default(),
    )
    .map_err(|error| EndpointApplicabilityError::Propagation(error.to_string()))?;
    finish(propagation, ApplicabilityBudgets::default(), None, true)
}
```

`finish` validates retained B, reconstructs C and readiness, independently
reconstructs both again, compares complete structures, then moves each table
into one ready value. Its `production` flag is private; `resolve_ea3e` is the
only production caller.

## 2. Sole provisional typestate

Source: `applicability.rs:170-179`

```rust
#[derive(Debug)]
pub(crate) struct Ea3eReadyOperationalProgram {
    propagation: EndpointPropagationTransaction,
    bound_declarations: ExplicitBoundDeclarationSet,
    bound_uses: ExplicitBoundUseSet,
    bound_use_decisions: EndpointAwareBoundUseDecisions,
    applicable_pending_obligations: ApplicablePendingObligations,
    inapplicable_uses: ProvenInapplicableExplicitUses,
    complete_matches: Box<[ExplicitBoundUseId]>,
    unused_declarations: Box<[ExplicitBoundDeclarationId]>,
    readiness: Ea3eReadinessWitness,
}
```

There is no raw constructor, `Clone`, `Default`, serialization, or public
field. No downstream phase accepts it.

## 3. Complete declaration reconstruction

Source: `applicability.rs:596-712`

```rust
fn reconstruct_declarations(
    propagation: &EndpointPropagationTransaction,
    meter: &mut ApplicabilityMeter,
) -> Result<ExplicitBoundDeclarationSet, EndpointApplicabilityError> {
    let bounds = retained_bounds(&propagation.base.source);
    // Every sealed record is encoded with source, sealed authority, topology
    // ordinal, canonical protocol, contract, origin, and schema bytes.
    // Records are sorted and collision-checked before dense local C IDs exist.
}
```

`validate_declarations` checks every retained field and then independently
calls `reconstruct_declarations` and compares the complete set.

## 4. Complete actual-use reconstruction

Source: `applicability.rs:713-921`

```rust
for relation in propagation.topology.invocations.iter() {
    // Open TopologyBound relations become OpenInvocation uses.
    // Closed definition/member candidate arms resolve through exact W1/control
    // relations and become ordinary or traversal candidate uses.
}

for manifest in propagation
    .base.source_binding.snapshot.control_dependencies.iter()
{
    // OpenExplicit traversal manifests become OpenTraversal uses.
}
```

No old pending record participates in use discovery. MaximalUnknown matches no
branch and creates no use. `validate_uses` independently rebuilds the set and
compares the complete records.

## 5. Detached coverage-root correction

Source: `applicability.rs:883-920`

```rust
fn is_detached_invocation_root(path: &[u8]) -> Result<bool, EndpointApplicabilityError> {
    let mut prefix = Vec::new();
    put_c_bytes(&mut prefix, EXPRESSION_ACCESS_DOMAIN)?;
    prefix.extend_from_slice(&IDENTITY_VERSION.to_le_bytes());
    prefix.push(0x02);
    Ok(path.starts_with(&prefix))
}
```

When the same expression has a structural occurrence, its B detached coverage
root is not a second executable use. A detached root that matches an exact
control-owned traversal candidate remains authoritative. Tests 023/024 exposed
and lock this distinction.

## 6. Canonical declaration and use encodings

Declaration encoding: `applicability.rs:604-636`

Use encoding: `applicability.rs:922-1007`

Both begin with distinct length-framed domains and schema/version. Both include
the complete EA-3D source identity. Declaration identity includes the retained
sealed-bounds bytes and topology-relative ordinal. Use identity includes kind,
stable B coordinate, declaration bytes, protocol coordinate, invocation,
candidate/arm, and optional traversal context. Compact fingerprints are always
checked against complete bytes.

## 7. Applicability and bound decisions

Source: `applicability.rs:1046-1292`

```rust
if let PropagatedReachability::ProvenUnreachable(conclusion) = &fact.reachability {
    // Require the exact selected proof and retain its proof-authority bytes.
} else if matches!(use_record.kind, OpenInvocation | OpenTraversal) {
    // Fresh OpenProtocolProvenance.
} else {
    match &refined.completeness {
        ExactAcyclic => OperationalBoundProfileV1::ExactOrMaximalUnknown
            .accepts(&declaration.contract, &refined.operational)?,
        RecursiveEquationBacked { .. } | ConservativeUnknown => {
            // Fresh KnownCandidateConformance with current requirements.
        }
    }
}
```

Only exact use-coordinate `ProvenUnreachable` authority creates
inapplicability. Unknown, partiality, recursion, fatality at the use, and
absence of an old pending record do not.

## 8. Fresh pending semantic-core bijection

Source: `applicability.rs:1293-1358`

```rust
old.push(encode_pending_core(propagation, &core)?);
old.sort();
let fresh = pending.records.iter()
    .map(|record| record.canonical_core_bytes.clone())
    .collect::<Vec<_>>();
if old != fresh {
    return Err(EndpointApplicabilityError::ProductionSemanticDrift);
}
```

The old side is reconstructed semantically from each retained EA-3D variant.
The fresh side was constructed from actual C uses. C-owned use IDs remain
independently validated relational metadata and do not enter the old identity.

## 9. Independent readiness reconstruction

Source: `applicability.rs:1359-1428`

The witness records counts for retained A/B source authority and C declarations,
uses, decisions, pending kinds, inapplicable and unused records, plus aggregate
work. Production additionally rejects any witness, support, proof, pruning, or
inapplicable use before readiness bytes can publish.

## 10. Fixture isolation

Source: `applicability.rs:486-518`

`finish_fixture` exists only under `#[cfg(test)]` and returns private
`FixtureApplicabilityResult`. It independently reconstructs fixture authority
but cannot return or wrap `Ea3eReadyOperationalProgram`.

## 11. Budgets, failure injection, and lifecycle

Budget definitions and checked meter: `applicability.rs:196-349`

Failure stages: `applicability.rs:350-369`

512 KiB tests: `applicability.rs:2528-2554`

Test 025 proves exact/one-below boundaries for all 17 C resources. Tests 009,
019, and 020 cover all reachable failure stages across open, candidate, and
complete fixtures. Tests 021/022 cover successful destruction and late failure
cleanup on 512 KiB.

## 12. Production matrix and firewalls

Test 026 finalizes all eleven B production carriers through C and requires zero
positive endpoint or inapplicability authority. Test 011 scans every compiler
source file outside the C owner/re-export chain and rejects a downstream name
of `Ea3eReadyOperationalProgram`.

The production portion of `applicability.rs` contains no:

```text
ProtocolOperationalBounds
EffectAuditedMonoCatProgram
from_parts / into_parts
Serialize / Deserialize
obligation discharge
completed-summary identity
```

## 13. Controlled fixture counts

| Fixture | Declarations | Uses | Complete matches | Fresh pending | Inapplicable |
| --- | ---: | ---: | ---: | ---: | ---: |
| identity | 0 | 0 | 0 | 0 | 0 |
| open traversal | 1 | 1 | 0 | 1 open | 0 |
| recursive traversal candidate | 1 | 1 | 0 | 1 candidate | 0 |
| MaximalUnknown | 0 | 0 | 0 | 0 | 0 |
| unused declaration | 1 | 0 | 0 | 0 | 0 |
| complete candidate | 1 | 1 | 1 | 0 | 0 |
| open ordinary invocation | 1 | 1 | 0 | 1 open | 0 |
| closed ordinary candidate | 1 | 1 | fixture-dependent | fixture-dependent | 0 |
| fixture proven unreachable | 1 | 1 | 0 | 0 | 1 |
| equal-canonical/distinct-local declarations | 2 | 0 | 0 | 0 | 0 |
| equal-canonical/distinct-local uses | 2 | 2 | 0 | 2 open | 0 |
| asymmetric equal-canonical use | 2 | 1 | 0 | 1 open | 0 |

## 14. Validation and deferrals

The authoritative command/result matrix is recorded in
`docs/audits/EFFECT_AUDIT_EA3E_C.md`.

Final pre-freeze test 031 proves that equal canonical protocol content cannot
substitute for the exact local declaration coordinate at an executable use.
The callable-materialization count discrepancy was independently reconciled:
the exact B and C filters both list and execute the same 56 tests, so the
earlier B audit value of 57 was documentation error only.

Review must not infer EA-4 authority. No applicable obligation has been
discharged, no final completed identity exists, no EffectAudited artifact is
published, and no downstream integration has begun.
