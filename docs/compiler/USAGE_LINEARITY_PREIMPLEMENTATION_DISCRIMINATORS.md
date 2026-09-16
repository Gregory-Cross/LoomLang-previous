# EI20 UL pre-implementation discriminators

Status: **Preparation only.** These are bounded discriminator specifications, not source syntax, implementation, execution, gate creation, or acceptance. They instantiate requirements of the [retained frozen UL contract](USAGE_LINEARITY_AUDIT_CONTRACT.md), subject to its producer handoff. References to the adopted v0.5 target refine wording only within its documentary-successor authority; they grant no implementation authorization. The candidate Foundation subset is not yet admitted. Exact input pins are retained in external `ei20/ul/DEPENDENCIES.json`; results and dependency reassessment are in the [EI20 account](../audits/LOOM_EI20_REPLAY_AND_ACCOUNTING.md).

## Discriminator pairs

### UL-D1 — Missing duplication guarantee is not intrinsic prohibition

**Negative/missing guarantee.** Use an interface whose exposed `Duplicable` guarantee is false with a concrete construction whose independently derived intrinsic capability is true. A consumer attempting duplication using only that interface must be rejected for unavailable exposed authority. It must not infer permission from the concrete implementation.

**Intrinsic-negative control.** Use a construction whose capture-derived capability cannot satisfy a duplication guarantee. Reject its substitution for a duplication-promising interface. This is different from a valid stronger construction hidden behind a weaker interface; neither control interprets protocol false as an express prohibition or invents a prohibition field.

**Lawful positive.** Expose duplication only through an already admitted pre-UL source, builtin, or generated protocol guarantee, then show the construction satisfies it and the consumer uses that exact guarantee. If the admitted scope has no such path, the positive remains pending; do not invent one to complete the pair.

**Governing requirements/disposition:** `USAGE_LINEARITY_AUDIT_CONTRACT.md` “Calls, captures, and loops”; `TARGET-FN-002`; `TARGET-EFFECT-004`, `-005`, `-008`; near-term “Carry these discriminators”; release-plan §2.2 “Genuine usage rejection.” No new gate.

### UL-D2 — Ownable captured callable: consume, discard, and escape differ

Use one construction-local, by-value owned capture whose lineage and lifetime root are known, under a selected consuming invocation protocol.

**Consume/discard pair.** One path commits call entry and transfers/consumes the callable/environment obligation exactly once under its invocation protocol. The paired unused-terminal path does not invoke it: that is discard and succeeds only with exact `Discardable` authority. A Rust drop or RC decrement is not semantic discharge.

Invocation itself is not universally consumption: a reusable callable's admitted
protocol may preserve its own obligation across calls. Keep that separate from
the consuming-protocol pair rather than assuming all captured callables are
consumed on first entry.

**Consume/escape pair.** One path invokes within the call-bound region. The paired path returns or stores the callable beyond that region: this is escape, not consumption. It requires the admitted escape policy plus capture-lifetime authority, or an authorized promotion that creates the specified owned successor obligation. “Owned capture” alone proves neither discard nor escape.

Use a positive escape counterpart only if the selected admitted interface already permits it; otherwise retain a semantic pending case.

**Governing requirements/disposition:** contract “Obligations and operations,” “Calls, captures, and loops,” and exit gate; `TARGET-FN-002`, `-003`; `TARGET-EFFECT-005`, `-006`, `-009`; release-plan §2.2 “Managed callable” and “Checked failure and resource discharge.” No new gate.

### UL-D3 — Equal status before versus after call-entry commit

Use the retained rule that arguments evaluate before application and that the complete argument vector commits atomically.

**Pre-entry failure.** A declared argument-preparation failure occurs before the vector commits. No callee transfer is published; already reached evaluation effects remain, and obligations stay with/discharge through the pre-entry owner.

**Post-entry failure.** The same public status occurs after successful call-entry transfer. The callee/failure contract now owns the transferred obligations and must discharge them exactly. Assert reached prefix, transition state, lineage, and responsible discharger—not status alone and not rollback.

This pair instantiates retained `TARGET-SEM-008`, `TARGET-EFFECT-002`, `TARGET-EFFECT-005/-009`, and the contract’s atomic argument-vector rule. Any fixture that distinguishes sibling arguments, effectful callee construction, capture production, or partial-application stages remains a stipulated semantic fixture under open `ADL-RESEARCH-005` (`T07` adoption / `T05` order-dependent implementation); it must not introduce source spelling or select an order.

## Capacity and initializer wording to preserve

Keep both labels: **private-entry capacity and prerequisite applicability** for a narrow authorized slice; **completed private V5-to-EffectAudited route capacity** before cutover. Minimum route wording:

> Applicable predecessor reviews, entry coverage, and narrow slice authorization → private I3 slices → completed-route capacity and remaining cutover dispositions → I3-E.

This preserves the current roadmap’s “applicable internal capacity joins before V5; release-scoped capacity joins Foundation” and its rule that entry selection is not final capacity acceptance.

Initializer applicability remains conditional on the actual selected predecessor and required corpus. Unrelated read-only I3 preparation does not wait for initializer implementation; initializer-dependent cases may not be omitted to claim the eventual corpus covered.

## Admitted-suite boundary

Before UL relies on the candidate Foundation subset, pin its actual syntax, compositions, limits, elaboration closure, exclusions, expected results, exceptions, and thresholds. A scalar slice cannot close UL’s full enabled-production-path exit; narrowing needs an owning disposition and fail-closed boundary. A usage negative must reach an expressible restricted resource or callable protocol and have a matching permitted interface/use.

Research remains in the separate [Draft14 candidate queue](../research/recovery/draft14-candidates.md); these UL discriminators create no research dependency.

## Stop

No implementation/proof was attempted. Source P is not a claim dependency; the reported seven `cfg(test)` additions do not change these pinned roadmap/contract definitions.
