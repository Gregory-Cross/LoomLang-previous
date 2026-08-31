# UsageLinearity Contract C2 Reconciliation

Status: accepted and frozen after the final bounded lineage-binding amendment.

Entry commit:

```text
b3473fb69675452541709417a3de92febf74bf0c
Harden the UsageLinearity audit contract
```

No Rust source, EffectAudit semantics, target, roadmap, backend, or production
pipeline behavior changed.

## Review synthesis

Three C1 re-reviews returned:

```text
GO WITH BOUNDED CONTRACT CORRECTIONS
```

All confirmed the pre-UL/post-UL callable cycle and insufficient authority of
legacy `OwnershipConvention`. The third review sharpened four corrections:
construction-local capture modes must not become protocol shape; duplicate and
promotion create value lineage rather than always creating obligations;
traversal callback acquisition differs from invocation behavior; and actual
analysis counters are not semantic identity.

## C2 corrections incorporated

1. Pre-UL protocol construction depends only on source/builtin/generated
   pre-UL requirements and guarantees.
2. A pre-UL closed candidate set meets candidates' pre-UL protocol guarantees,
   never post-UL intrinsic capture results.
3. Post-UL may compute an audited intrinsic meet for reporting/validation, but
   cannot retroactively define or strengthen protocol authority.
4. The roadmap phrase “candidate usage capabilities” is explicitly interpreted
   as conservative candidate protocol authority available at CM. If producer
   census cannot sustain that interpretation, the handoff requests a bounded
   roadmap clarification rather than creating a phase cycle.
5. Logical capture paths and modes are moved to
   `CallableConstructionCaptureContract`; different constructions implementing
   one protocol may have different capture arities and modes.
6. Legacy `OwnershipConvention` is only pre-representation evidence.
   UL-CM-HANDOFF must derive separate semantic parameter/result modes from exact
   source, builtin, or generated authority before UL can consume them.
7. Duplicate and promotion are `UsageTransitionKind` values. They create exact
   semantic value lineage; resulting values receive explicit obligations only
   when their capability/profile requires them.
8. Duplicate/promotion result origins and action roles are domain-separated and
   canonical.
9. Traversal callback-value acquisition, per-invocation environment
   consumption, and invocation cardinality are separate authorities.
10. OptionMap None and VectorMap allocation failure still follow callback
    acquisition semantics despite zero invocations.
11. Repeated use of one callback binding with consumed environment rejects in
    V1 unless an explicit regeneration/duplication rule exists.
12. Fst/Snd are structural projection identities. An exact upstream
    `EliminationUsageContext` selects borrowing versus consuming semantics;
    physical ownership never selects it.
13. Consumer rule seeds contain no obligation/state/transition/loop identity.
    Canonical identity construction is strictly acyclic.
14. One `CallableAdmissionRecord` proves one admission event. A genuinely open
    protocol also requires universal
    `RuntimeCallableAdmissionPolicyAuthority`; current production has neither
    general producer and remains fail-closed.
15. Loop current/next obligations are finite static recurrence slots, not
    per-runtime-iteration identities. Exact slot grammar is deferred to UL-B.
16. Without a liveness certificate, Wave 1 proves finite-transition safety,
    exit obligations, and recurrence invariants—not eventual consumption on an
    uncertified infinite execution.
17. Budget ceilings, policy versions, actual counters, and peak work remain in
    readiness/reporting and do not affect semantic or evidence identity.
18. Cross-field callable coherence remains mandatory for UL-CM-HANDOFF,
    including capture arity, lifetime, multiple/consumed coherence,
    duplicability, escape, and promotion cases.
19. `UsageObligationIdentity` binds the exact
    `SemanticValueLineageIdentity`. Initial obligations bind the canonical
    zero-predecessor lineage; duplicate/promotion successor obligations bind
    the exact result lineage of their producing transition. Any redundant
    readable value origin must reconstruct from that lineage.
20. Independent reconstruction rejects a successor obligation with the right
    origin but wrong lineage, a transition whose result lineage and obligation
    disagree, and lineage substitution under equal capability/origin-shaped
    data.

## Frozen architecture not reopened

- independent Duplicable and Discardable;
- affine distinct from relevant;
- explicit builtin semantic capability registry;
- immutable obligations plus path state and transitions;
- terminal taxonomy;
- ultimate borrow roots and Phi;
- semantic promotion evidence versus physical realization;
- atomic call entry;
- OptionMap/VectorMap/Iterate EffectAudit authority;
- finite recursive callable equations;
- W3 deferral of recursive-AVS capability GFP implementation;
- exhaustive local rules;
- evidence/program identity separation;
- exact resource ceilings and bounded lifecycle tests;
- UL-A/UL-B nonpublication and UL-C-only final authority;
- EffectAudit.

## Next allowed action

The narrow C2 review accepted the umbrella UsageLinearity contract after the
lineage-binding amendment. The only next authorized work is:

```text
UL-CM-HANDOFF CONTRACT ONLY
```

That contract is limited to producer census, canonical protocol guarantee
grammar, new semantic parameter/result call modes, field-specific orders and
cross-field validity, the pre-UL closed-set meet, universal open admission
policy, identity/version consequences, CM regeneration, and downstream
EffectAudit reconstruction/revalidation.

No Rust implementation is authorized.
