# Final Narrow Review Input: UL-CM-HANDOFF-C1

Status: review complete. Two independent reviews returned
`GO WITH ONE BOUNDED C1 CORRECTION`; the shared recursive-current correction is
recorded in `USAGE_LINEARITY_CM_HANDOFF_C1_FINAL.md`.

Return one leading verdict:

```text
GO — FREEZE UL-CM-HANDOFF CONTRACT
GO WITH ONE BOUNDED C1 CORRECTION
NO-GO — CORRECTED-CLAUSE CONTRADICTION
```

Review only the four corrected clauses below in:

```text
docs/compiler/USAGE_LINEARITY_CM_HANDOFF_CONTRACT.md
docs/audits/USAGE_LINEARITY_CM_HANDOFF_C1.md
```

Authority base:

```text
42b14b14402096d4e00c5343ba7dc785dfb4762b
Freeze the UsageLinearity umbrella contract
```

Correction entry:

```text
52ba9d91437fd9eea004d58e5155774892ddc4ec
Specify the UsageLinearity CM handoff
```

No Rust implementation, EffectAudit change, UsageLinearity implementation,
pipeline change, backend reopening, target edit, or roadmap edit is proposed.

## 1. Exact protocol declaration identity

The corrected layering is:

```text
CallableSemanticProtocolIdentity
    extensional domain + codomain + semantic effect

StableCallableProtocolDeclarationIdentity
    exact producer-owned protocol declaration/creation coordinate

TopologyBoundCallableProtocolRefV5 {
    local,        // artifact-local lookup only
    declaration,  // stable exact declaration identity
    semantic,     // extensional semantic content
}
```

Declaration identity is derived by producer:

```text
source-declared   -> stable bound declaration key
builtin           -> versioned builtin protocol declaration identity
compiler-generated -> exact stable generating definition/construction/
                      protocol-creation coordinate
imported          -> verified imported declaration identity
```

It never derives from signature-table insertion order. The local coordinate is
excluded from canonical bytes. Candidate/protocol requirements, calls,
traversals, open-admission authorities, and V5 relations bind the declaration
identity as well as semantic content. Canonical tables order by complete stable
declaration bytes, never by the local coordinate.

Confirm:

1. equal semantic and usage bytes cannot merge two declarations;
2. raw local-ID renumbering preserves stable bytes;
3. declaration substitution rejects even under equal semantic content;
4. content-only lookup is valid only when exactly one declaration matches;
5. complete-byte comparison, not digest equality, remains authoritative.

## 2. Logical parameter usage profile

The corrected authority is:

```text
SemanticParameterUsageProfileV1 {
    application_convention_identity,
    logical_parameters: [
        { ordinal, semantic_object, mode: Trivial | Borrowed | Consumed }
    ],
}
```

It describes logical source/user parameters, not ABI parameters. Hidden closure
environment use remains `EnvironmentConsumption`. The exact application
convention distinguishes:

```text
zero logical arguments
one logical Unit argument
one logical product value
multiple logical arguments represented by a product convention
```

V1 independently assigns each logical parameter `Trivial` for the supported
structurally trivial grammar and `Consumed` for a supported nontrivial object.
`Borrowed` has no current generated producer. Missing application-convention
authority fails closed; domain-product flattening is forbidden.

The meet requires exact application-convention identity, logical arity,
per-ordinal semantic object, and elementwise mode. Whole-codomain result mode is
retained because a morphism has one semantic result value; it is not physical
flattening.

Confirm that this can express future heterogeneous contracts such as:

```text
(Consume<S>, Borrow<A>) -> S
```

without claiming the current bootstrap syntax already produces them.

This follows target requirement `TARGET-FN-001`: multiple source parameters use
an explicit source application convention plus a derived product tree or
curried structure. It does not authorize reconstructing that boundary from the
product tree alone.

## 3. Capture-lifetime semantics and recursive constructions

The corrected meanings are:

```text
NoCaptures:
    no semantic captured-environment lifetime dependency

CapturedEnvironment:
    validity depends on construction-local, nonstatic environment authority

Static:
    lifetime comes from stable static semantic authority rather than dynamic
    construction authority
```

`FixConstruction` and every `CurryConstruction` marked recursive by exact
`recursive_callable_sites` authority are `CapturedEnvironment` under
`RecursiveCurrentLifetimeV1`, regardless of ordinary logical capture count.
An otherwise equivalent nonrecursive zero-capture Curry is `NoCaptures`.
`CatCurrentClosure` is valid only inside the corresponding recursive helper.
The rule is semantic and does not use physical closure planning or the mere
presence of a current-closure node as its recursion selector.

The current source evidence is the explicit recursive-callable authorization in
`src/pcg/arena.rs` and CM's construction of recursive candidate helpers from
both `CatFix` and `CatCurry` sites whose sealed recursive-site bit is true.
Closure planning is not part of the proof.

`CurrentClosureReference` inherits the exact enclosing recursive-construction
requirement, whether Fix or recursive Curry. It gains no independent lifetime,
self-retention, duplication, escape, or static-root authority.

## 4. Occurrence-local candidate origins

For one candidate arm at one exact callable-flow occurrence, use exactly the
complete set of direct/construction subject origins proven by sealed W1-CM flow
authority to produce that candidate there.

The candidate-definition subject binds the stable flow-occurrence identity and
canonical candidate-arm ordinal in addition to the complete ordered origin set.
Authority from another occurrence cannot be substituted merely because its
candidate definition or origin list is equal.

The stable flow occurrence is an acyclic CM seed: canonical owner-definition
identity plus independently reconstructed owner-relative occurrence path, exact
flow kind, and arm ordinal. It excludes `DefId`/`MonoCatId`, does not depend on
the V5 topology identity that contains it, and is not a later EA-4/UL behavior
coordinate.

Current CM already reconstructs owner-relative occurrence paths and validates
them as derived indexes before canonical topology encoding. C1 versions that
authority; it does not derive occurrences from numeric node IDs.

Do not union unrelated constructions merely because their helper `DefId` is
equal. Missing exact provenance becomes Open or `UnsupportedInV1`; it is never
guessed or silently omitted. Subject requirements are met at that occurrence
before the candidate-definition protocol meet.

Confirm that this wording matches current W1-CM occurrence-sensitive candidate
flow rather than definition-name provenance.

## 5. Five added implementation crucibles

The prior 55 categories remain required, with these corrected interpretations:

```text
old parameter-mode mismatch
    -> exact application convention/logical arity/per-ordinal profile mismatch

legacy ownership cannot mint parameter mode
    -> legacy ownership cannot mint the logical parameter profile

BorrowedFrom source validation
    -> exact logical parameter ordinal and matching profile
```

C1 adds:

56. two declarations have equal semantic protocol and usage bytes but distinct
    declaration identities; cross-substitution rejects, local-ID renumbering
    preserves stable bytes, and content-only lookup rejects ambiguity;
57. one logical profile contains heterogeneous Trivial/Borrowed/Consumed modes
    without collapsing them to one domain-level mode;
58. logical arity, source application convention, or per-ordinal semantic-object
    mismatch produces `NoCommonProtocol` even when flattened domain shape agrees;
59. recursive-current lifetime reconstruction binds
    `RecursiveCurrentLifetimeV1`: Fix and recursive Curry remain
    `CapturedEnvironment` with empty ordinary capture lists, an otherwise
    equivalent nonrecursive zero-capture Curry is `NoCaptures`, CurrentClosure
    inherits the exact enclosing recursive construction and mints no independent
    authority, and physical-layout-derived replacement rejects;
60. two constructions share a candidate helper definition but only one reaches
    the tested flow occurrence; only the reachable origin participates, while
    unavailable exact provenance fails closed.

## 6. Accepted clauses not reopened

Do not reopen without a concrete contradiction in C1:

- current blanket CM fields are insufficient authority;
- construction captures are local and absent from protocol grammar;
- reviewed ordinary invocation/environment/escape/capability rules;
- field-specific meet and satisfaction;
- capability false means no guarantee;
- post-UL capability cannot repair predecessor authority;
- open-runtime admission remains fail-closed;
- V4 cannot be relabeled V5;
- old EffectAudited artifacts remain immutable;
- fresh EA-1 through EA-4 reconstruction is mandatory;
- production remains stopped at `UsageLinearityAuditUnavailable`.

If accepted, authorize only a separately specified implementation checkpoint.
Do not request implementation as part of this narrow review.
