# UsageLinearity Contract C1 Reconciliation

Status: bounded docs-only correction complete; superseded for active review by
`USAGE_LINEARITY_CONTRACT_C2.md`.

Entry commit:

```text
14b60fbf90a7786ec2ff7e346144a81a8b4d3d68
Specify the UsageLinearity audit contract
```

No Rust source, EffectAudit semantics, target, roadmap, backend, or production
pipeline behavior changed.

## Verdict disposition

Two independent reviews returned:

```text
GO WITH BOUNDED CONTRACT CORRECTIONS
```

They agreed that the phase architecture is sound, EffectAudit remains frozen,
the physical-authority firewall is correct, and UL-CM-HANDOFF contract work may
begin only after one documentation correction.

## Corrections incorporated

1. The detailed contract status is now under adversarial re-review rather than
   prematurely frozen.
2. Callable authority is split into candidate-intrinsic capability,
   protocol-level guarantees, and protocol-exposed capability.
3. Protocol false means “not guaranteed,” not “prohibited.”
4. V1 freezes separate satisfaction/meet rules for capability, invocation
   multiplicity, environment consumption, capture lifetime, capture modes, and
   escape policy.
5. Audited callable authority retains capture lifetime, exact capture modes,
   protocol requirement identity, and conformance evidence.
6. Genuinely open runtime callable admission remains fail-closed because no
   general admission producer currently exists.
7. Any canonical CM handoff amendment requires CM regeneration and downstream
   EffectAudit reconstruction/revalidation with a fresh predecessor identity;
   frozen artifacts are never mutated.
8. `OwnershipConvention` is classified as the existing pre-representation
   semantic call convention; physical LIR/ABI ownership enums remain excluded.
9. `BuiltinUsageCapabilityRegistryV1` is required because no current semantic
   scalar registry exists. Unit, I64, and Bool receive explicit semantic
   unrestricted rules; Ordering remains a reconciled gap.
10. Empty product/Unit authority is distinguished from unsupported current
    empty-coproduct/Never authority.
11. Stable immutable `UsageObligation` is separated from path-sensitive
    `UsageStateRecord` and `UsageTransition`.
12. Authorized consumers bind exact occurrences, destinations/protocols,
    transfer relations, and rule-schema identities.
13. Proven-unreachable, process-fatal, divergence/recurrence, normal return, and
    recoverable failure have distinct usage semantics.
14. Promotion permission binds
    `PromotionPermissionEvidenceIdentity`, not a naked Boolean.
15. `SemanticOwnershipTransfer` is renamed `UsageObligationTransfer`.
16. Atomic call-entry preflight/commit/outcome semantics are frozen.
17. High-risk `MonoCatNode` variants have explicit local usage rules in
    addition to exhaustive no-wildcard coverage.
18. `SemanticValueOrigin`, typed semantic action roles, and
    `SemanticBorrowRootId` receive canonical grammars.
19. `UsageAuditEvidenceManifestIdentity` is separated from
    `UsageAuditedProgramIdentity`.
20. Exact V1 resource limits, checked aggregate accounting, failure injection,
    iterative destruction, and 512 KiB success/late-failure lifecycle tests are
    required.

## Preserved boundaries

- `EffectAuditedMonoCatProgram` remains the sole future input.
- `UsageAuditedMonoCatProgram` remains unmintable until UL-C.
- production lowering remains stopped at
  `UsageLinearityAuditUnavailable`.
- target signing, optimization, classification, ownership, LIR, and backend
  remain sealed.
- recursive callable usage equations remain Wave 1.
- recursive-AVS capability greatest-fixed-point implementation remains deferred
  to W3-LIST-REP; Wave 1 freezes only its admissible equation interface.
- OptionMap, VectorMap, and Iterate keep their distinct EA-4 control authority.

## Next allowed action

After adversarial acceptance of C1:

```text
UL-CM-HANDOFF CONTRACT ONLY
```

That checkpoint must census requirement producers, freeze the canonical
protocol grammar and exact source/generated/builtin authorities, prove
candidate-satisfies-protocol rules, specify identity consequences, and plan
downstream reconstruction.

It must not modify CallableMaterialization Rust, publish UsageLinearity
authority, or reopen EffectAudit architecture.
