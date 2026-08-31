# Adversarial Review Input: UsageLinearityAudit Contract

Status: UL-C1 docs-only re-review package. The two initial adversarial reviews
returned `GO WITH BOUNDED CONTRACT CORRECTIONS`; those corrections are now
incorporated. No UsageLinearity Rust implementation or production backend
transition is claimed.

## Authority and scope

Review:

- `docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md`;
- `docs/roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.2.2.md`;
- `docs/compiler/USAGE_LINEARITY_AUDIT_CONTRACT.md`;
- `docs/compiler/USAGE_LINEARITY_AUDIT.md`;
- `docs/audits/USAGE_LINEARITY_CONTRACT_C1.md`;
- current EA-4 publication and callable-topology source;
- current physical ownership/LIR source only to verify the authority firewall.

Do not recommend Rust implementation until this contract is frozen. Do not
reopen EffectAudit without a concrete contradiction in committed source.

## Current factual boundary

Current production authority is:

```text
EffectAuditedCompilation
    owns EffectAuditedMonoCatProgram
    -> UsageLinearityAuditUnavailable for LIR/backend/JIT requests
```

Current source does not contain `UsageLinearityAudit`,
`UsageAuditedMonoCatProgram`, `CallableUsageContract`,
`AuditedCallableUsageContract`, `SemanticBorrowRootId`,
`UsageObligation`, `PromotionRequirement`, or `LoopBackedgeUsagePlan`.

It does contain substantial downstream physical ownership machinery. The
review must reject any proposal that treats that machinery as upstream semantic
authority.

## UL-C1 corrections to verify

Verify that the revised contract now:

- distinguishes candidate-intrinsic capability, protocol guarantees, and
  protocol-exposed capability;
- defines V1 field-specific satisfaction and closed-set rules;
- retains capture lifetime and capture-mode conformance;
- uses an explicit builtin semantic capability registry rather than fictional
  existing authority;
- splits immutable obligation identity from path state and transitions;
- distinguishes unreachable, fatal, divergence, normal, and recoverable
  terminal semantics;
- binds promotion and consumer authority to exact evidence/occurrences;
- freezes atomic call entry and explicit high-risk local node rules;
- defines canonical semantic origins, action roles, and borrow-root identity;
- separates usage evidence-manifest and program identity;
- freezes exact resource/lifecycle bounds;
- requires downstream reconstruction rather than mutation after any canonical
  CM handoff change.

The requested re-review should identify only remaining contradictions or
implementation blockers. It should not repeat an incorporated correction
without citing the revised clause that remains inadequate.

## Concrete source reconciliation requiring review

### CallableMaterialization handoff

`CallableProtocolRequirement` exists, is canonicalized, and is documented as an
interface-level pre-UsageLinearity record. However, every declared/resolved
protocol currently receives the same values (`Multiple`, `Borrowed`, no capture
modes, `CapturedEnvironment`, `MayEscape`, both `required_*` booleans false).

Review questions:

1. Does the contract correctly classify this as a bounded CM -> UL interface
   gap rather than a UsageLinearity inference opportunity?
2. Must `required_duplicable` / `required_discardable` be renamed or replaced
   because false means "not required," not necessarily "prohibited"?
3. Which source or primitive authority should construct the requirement?
4. Is a conservative meet over closed candidates sufficient and deterministic?
5. What exact runtime admission proof is required for open protocols?
6. Does any proposed correction accidentally move capture-derived conclusions
   upstream into CallableMaterialization?

### Traversal and recurrence authority

EffectAudit distinguishes OptionMap, finite-carrier VectorMap, and potentially
unbounded Iterate. Review whether UsageLinearity preserves:

- OptionMap's zero-or-one arm-selected callback;
- VectorMap's one selected binding with repeated dynamic invocations;
- allocation/callback normal and recoverable failure paths;
- Iterate capture/state/result/exit/continue authority;
- a finite recursive usage-equation analysis without runtime unfolding.

Reject any design that equates repeated invocation with duplicating the
callable value or flattens all three constructs into one call-count rule.

## Mandatory adversarial questions

### Phase authority

1. Can any public constructor, accessor, raw-parts API, clone, serializer, test
   fixture, feature configuration, or sibling module mint a usage-audited proof?
2. Can target signing or representation classification consume an
   EffectAudited artifact directly?
3. Does the owning session prevent partial UL-A/UL-B authority escaping?
4. Does production remain stopped at `UsageLinearityAuditUnavailable` until
   UL-C?

### Capability semantics

5. Are Duplicable and Discardable truly independent?
6. Are affine and relevant kept distinct?
7. Can pointer shape, Rust traits, RC count, copy instructions, drop glue, or a
   no-op sink influence semantic capability?
8. Are empty products/sums and callable leaves handled semantically rather than
   by physical leaf count?
9. Are recursive AVS equations frozen without falsely claiming the W3 solver?

### Stable identity

10. Is a usage occurrence based only on behavior authority and owner-relative
    structure, excluding proof payloads and arena IDs?
11. Are occurrence, capability evidence, and obligation identities separated by
    domain tags?
12. Are complete canonical bytes compared after digest matches?
13. Do reordered arenas, maps, and query sequences leave identities unchanged?

### Obligations and paths

14. Are normal and recoverable failure paths both checked?
15. Can a relevant/linear value disappear through fatal, divergence, or
    unreachable status that UsageLinearity invented rather than consumed from
    sealed EffectAudit authority?
16. Does every semantic consumer have an explicit rule and identity?
17. Is arm-entry consuming-pattern transfer atomic?
18. Can a join lose a predecessor-specific obligation state?

### Borrowing and promotion

19. Does nested projection preserve the ultimate root and complete path?
20. Can a differing-root join silently choose one root?
21. Are Phi alternatives ordered by canonical control authority?
22. Does semantic promotion permission remain separate from physical
    retain/copy realizability?
23. Can current LIR `BorrowRoot` or `Retain` be imported as proof?
24. Do multiple borrowed call results from one source preserve aliasing?

### Calls and captures

25. Is an argument vector validated atomically against consume/borrow aliasing?
26. Can captures only restrict the protocol?
27. Can an open indirect site proceed without explicit conservative admission?
28. Is repeated invocation distinguished from duplication of the callable?
29. Does dictionary method escape require promotion while the dynamic lifecycle
    firewall remains closed?

### Loops

30. Does `LoopBackedgeUsagePlan` exclude all target/representation data?
31. Is preparation fallible but commit parallel and infallible?
32. Can old and new obligations be simultaneously live or both dead?
33. Does a recoverable preparation failure preserve the current iteration state?
34. Are recursive callable usage equations solved over finite EA-4 components
    without unfolding?

### Exhaustiveness and tamper resistance

35. Is every `MonoCatNode` variant explicitly registered without a wildcard?
36. Are surviving EvidenceOperation, Drop, and RcInc rejected at this phase?
37. Is Metadata transparent but incapable of hiding topology?
38. Are derived indexes independently reconstructed?
39. Does tampering with capability, root, obligation, terminal, or loop records
    fail closed?
40. Are resource budgets checked during construction and reconstruction?

## Suggested checkpoint split

```text
UL-CM-HANDOFF
    freeze the exact CallableProtocolRequirement semantics and construction

UL-A
    capability evidence, finite structural derivation, exhaustive local rules,
    and callable interface authority

UL-B
    path-sensitive obligations, borrowing, promotion requirements, call joins,
    branch/failure joins, recursive callable equations, and loop plans

UL-C
    independent reconstruction, canonical publication, consuming pipeline
    transition, and downstream typestate sealing
```

Each checkpoint requires a contract review before implementation and an
implementation review before the next checkpoint. Do not collapse UL-C into
UL-A or publish a nominal output early.

## Requested verdict format

Return exactly one leading verdict:

```text
GO
GO WITH BOUNDED CONTRACT CORRECTIONS
NO-GO
```

Then list:

1. contradictions with target v0.3.2 or roadmap v0.2.2;
2. semantic/physical authority leaks;
3. missing invariants or rejection cases;
4. identity/canonicalization risks;
5. CM -> UL interface corrections;
6. required changes before contract freeze;
7. whether UL-CM-HANDOFF may begin.
