# UL-CM-I2B-D-C1 Contract Review Input

Status: documentation-only corrected contract; stop for adversarial review.
No I2B-D Rust is authorized by this package.

## Review target

Primary contract:

```text
docs/compiler/USAGE_LINEARITY_CM_I2B_D_PROSPECTIVE_TOPOLOGY_V5.md
```

Frozen predecessor authority:

| Authority | Identity |
| --- | --- |
| I2B-C conformance/tag target | `ea3071dee4727c952273092d25318f64390188b7` / `loom-v0.3.2-ul-cm-i2b-c` |
| I2B-C-R1 source | `30e5a1a7f02f3841f8524d99e5abd1a611e32030` |
| I2B-C-R1 audit | `b91c30949ae14521b3e314f214eeb8fd0ca0d538` |
| Entry remote comparison | ahead 10, behind 0 |
| Entry worktree | clean |

I2B-C-R1 is frozen and is not under review. Review only whether the corrected
I2B-D contract is sufficient to authorize a later private implementation.

## Production boundary

Production remains exactly:

```text
CallableMaterialization V4
    -> EffectAudit V4 predecessor
    -> EffectAuditedCompilation
    -> UsageLinearityAuditUnavailable
```

The package makes no Rust change and does not authorize V5 publication,
EffectAudit migration, UsageLinearity, target work, or backend work.

## Central semantic rule

```text
call-graph reachability
    is not erased by requirement incompatibility

but

successful V5 publication
    requires every usage-authority blocker to be discharged
```

The review should reject any design in which an incompatible, unsupported, or
not-yet-admitted callable candidate disappears before call-graph/SCC assembly.

## C1 corrections presented for review

### 1. Exact source call taxonomy

The contract freezes these seven and only these seven current semantic kinds:

```text
ApplyStatic
TailCallToDefinition
TailSelfRecurrence
CurrentClosureInvocation
OrdinaryIndirectEval
OptionTraversalCallback
VectorTraversalCallback
```

The source mapping is explicit:

| Source | V5 | V4 projection |
| --- | --- | --- |
| `CatApplyStatic` | `ApplyStatic` | `Direct` |
| `CatTailRec`, other target | `TailCallToDefinition` | `Direct` |
| `CatTailRec`, self target | `TailSelfRecurrence` | `RecursiveCurrent` |
| `CatEval(CatCurrentClosure, ...)` | `CurrentClosureInvocation` | `RecursiveCurrent` |
| other `CatEval` | `OrdinaryIndirectEval` | `Indirect` |
| OptionMap callback | `OptionTraversalCallback` | corresponding traversal |
| VectorMap callback | `VectorTraversalCallback` | corresponding traversal |

Tail-self uses current morphism input and does not require construction-origin
authority. Current-closure invocation uses explicit arguments and must bind the
exact enclosing Fix/recursive-Curry construction, recursive helper, and
`RecursiveCurrentLifetimeV1`.

Direct records bind either:

```text
ExplicitArgumentExpression
CurrentMorphismInput
```

with exact source application convention and logical coordinates.

Questions for reviewers:

- Is any current MonoCat call-bearing form absent?
- Can generated-helper/global-initializer classification remain target metadata
  rather than a call kind?
- Does any direct form lack the semantic argument authority required by later
  UsageLinearity?

### 2. Behavior-only graph/SCC identity

Graph-native authority is limited to:

```text
LanguageCallOccurrenceIdentityV5 {
    source_owner,
    owner_relative_structural_path,
    call_site_kind,
    callback_component_path,
}

ConcreteDirectCallEdgeV5 {
    call_occurrence,
    target_owner,
}

ConcreteCandidateCallEdgeV5 {
    call_occurrence,
    v5_candidate_ordinal,
    target_owner,
}

OpenCallableDependencyV5 {
    call_occurrence,
    semantic_protocol_content,
    open_kind,
}
```

Graph/SCC bytes explicitly exclude candidate origin-set identity, requirements,
meet outcomes, declaration/admission authority, I2B-C relation identity,
captures, blockers, readiness, and V4 authority.

The common core separately relates each behavior edge/open dependency to its
complete provenance, usage, and blocker authority. Review whether this cleanly
preserves:

```text
graph/SCC = runtime-call possibility
full topology = runtime possibility + semantic justification/status
```

Required invariance:

- changed origin with the same occurrence/target preserves graph/SCC;
- changed guarantee preserves graph/SCC;
- changed open admission/declaration authority preserves graph/SCC;
- changed target/path/callback/call kind changes invocation authority.

### 3. One common complete core for eligible and blocked outcomes

Both outcomes contain an identical-shaped
`PrivateCallableTopologyV5AssemblyCore` with the full definition, construction,
usage, candidate, graph, SCC, condensation, index, and reconstruction inventory.

```text
Eligible { core, prospective_topology_identity, readiness }
Blocked  { core, blockers, blocked_assembly_identity, readiness }
```

Eligibility cannot trigger a second or filtered graph build. A controlled
compatible/incompatible pair with identical candidate targets must have equal
graph/SCC/condensation authority; the incompatible edge must remain in the
blocked core.

### 4. Blocker normal form and error boundary

Top-level blockers are limited to:

```text
ClosedUseNoCommonProtocolBlocker
UnsupportedClosedUseRequirement
OpenAdmissionAuthorityMissing
UnsupportedCallableConstruction
DirectCallUsageRuleUnavailable
```

There is one top-level closed-use no-common blocker per closed use. Candidate
failures remain nested in the complete I2B-C closed-use record.

```text
complete and valid but unsupported V1 rule
    -> Blocked

missing / foreign / contradictory / malformed authority
    -> Error
    -> no Eligible or Blocked result
```

Review whether any other complete semantic condition requires a first-version
top-level blocker rather than an error or later UL requirement.

### 5. Path/resource authority

Records use sealed upstream occurrence identities where possible. Every
embedded owner-relative structural-path component is separately charged.
Resources also cover blocker memberships, cross-relations, graph/SCC work,
canonical bytes, independent reconstruction, aggregate work, and peak live
state. Exact-limit, one-under, overflow, late failure, and 512 KiB stack
crucibles are mandatory.

## SCC design submitted for review

The contract requires iterative deterministic construction over vertices
ordered by complete V5 owner bytes. Exact occurrence edges remain distinct;
adjacency is deduplicated only for reachability/SCC traversal. Every definition
belongs to exactly one SCC. Members receive dense ordinals in owner-byte order.
Open dependencies create no fake vertex but mark the owner SCC
`ContainsOpenIndirect`.

The condensation graph is acyclic and gets deterministic callee-first order
with complete SCC bytes as tie-break authority. External references bind target
owner plus member/entry coordinate, not a recursively embedded target SCC
digest. Independent reconstruction uses a different legal worklist order and
compares complete records/bytes.

Reviewers should challenge:

- irreducible and self-recursive graphs;
- parallel occurrence edges and deduplicated adjacency;
- calls nested under Iterate steps;
- open and concrete dependencies coexisting in one SCC;
- deterministic callee-first ordering with independent SCCs;
- dependency cycles in the identity grammar.

## Canonical identity dependency graph

```text
sealed V5 owners + structural occurrences
    -> behavior-only call occurrences
    -> concrete edges / open dependencies
    -> LanguageCallGraphIdentityV5
    -> SCC records + condensation
    -> CallableSccAuthorityIdentityV5

sealed I2B-A/B/C authority + direct/capture relations
    + graph/SCC authority
    -> PrivateCallableTopologyV5AssemblyCore
    -> ProspectiveCallableTopologyIdentityV5
       or BlockedAssemblyIdentityV5 + blockers
```

No identity may recursively include itself or depend on V4, target, ABI,
layout, RC, LIR, arena allocation, worklist order, physical source path, or
diagnostic span.

Separate canonical domains exist for occurrences, edges, open dependencies,
graph, SCC, SCC authority, condensation, successful topology, blocked assembly,
blocker, readiness, V4 correspondence, and reconstruction witness.

## Required adversarial findings to seek

The review should attempt to construct a counterexample where:

1. V4 coarse `RecursiveCurrent` causes V5 tail-self/current-closure aliasing.
2. A direct call loses its actual argument source.
3. An origin/protocol/admission change contaminates graph or SCC identity.
4. An incompatible candidate disappears from a blocked graph.
5. Eligible and blocked results build different graph cores.
6. A missing predecessor fact is laundered into a blocker.
7. Candidate no-common evidence creates duplicate top-level blockers.
8. An open call fabricates a vertex or concrete target.
9. A path or nested membership evades resource accounting.
10. V4 comparison data enters native V5 identity.
11. a digest match avoids complete-byte collision checking.
12. independent reconstruction trusts any derived index or stored count.

## Contract crucible summary

The primary contract requires 25 groups covering call-kind distinctions,
argument relations, recursive-current authority, identity purity, shared blocked
core, blocker normal form, error separation, open dependencies, parallel edges,
Iterate traversal, deterministic perturbation, collision closure, tamper
rejection, resource/stack lifecycle, terminal V4 projection, and unchanged
production cutoff.

## Files in this checkpoint

```text
docs/compiler/USAGE_LINEARITY_CM_I2B_D_PROSPECTIVE_TOPOLOGY_V5.md
docs/audits/USAGE_LINEARITY_CM_I2B_D_CONTRACT_REVIEW_INPUT.md
docs/compiler/USAGE_LINEARITY_CM_HANDOFF_IMPLEMENTATION.md
docs/audits/LANGUAGE_COMPILER_CONFORMANCE_MATRIX.tsv
```

No Rust, tests, snapshots, target code, or backend files may change.

## Requested disposition

```text
GO
    -> freeze the corrected I2B-D contract
    -> authorize private I2B-D implementation only

GO WITH BOUNDED CORRECTIONS
    -> amend documentation only
    -> do not implement Rust until corrected contract review

NO-GO
    -> identify a semantic authority contradiction
    -> do not reopen frozen I2B-C without direct source evidence
```

Current requested state:

```text
I2B-D-C1 contract:                  READY FOR ADVERSARIAL REVIEW
I2B-D Rust:                         WAIT
CallableTopology V5 publication:   NO
EffectAudit migration:             NO
UsageLinearity:                     NO
Target/backend phases:             SEALED
```
