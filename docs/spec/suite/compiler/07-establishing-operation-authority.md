# Establishing operation authority

The Loom Compiler and Execution Contract. Draft component; exact assembly membership is recorded in the manifests.

The [language chapter](../language/07-operations-definedness-and-failure.md) described a Boolean operation that returns `True` on `False` and is undefined on `True`. We now follow how a compiler establishes permission to use it. The contract calls the example F05. Each record below is a semantic sketch, not a proposed wire format, Rust type or additional mandatory pass.

This chapter describes target obligations. The [implementation baseline](../implementation-baseline.md) traces the current source and identifies the present production stop. Basic frontend identities are introduced in [Binding and semantic identities](01-binding-and-semantic-identities.md).

## Ask what the consumer needs

The governing rule [COMP-OP-001](08-establishing-model-authority.md#COMP-OP-001) now belongs to its dedicated chapter. The following explanation retains this operation example's local consequences.


**Explanation.**

The local example has branching dependencies:

```text
formed presentation + complete interpretation + admitted evidence
    → certified mathematical model
        → semantic-only query, if its query contract is met
        + checked implementation correspondence
        + exact actual-use domain and operational authority
            → executable use, followed by mandatory compiler audits
```

No branch is “more true” than another. Each provides a different guarantee. A query about the model may finish without code generation; a backend request needs substantially more authority than that same model query.

<details><summary>Provenance and language correspondence</summary>

`TARGET-CHECK-001`, `TARGET-CHECK-002`; `algebra` LA-01, LA-10; `generic` G-01. See [LANG-OP-004](../language/08-theories-models-and-interpretations.md#LANG-OP-004).

</details>

## Form a complete interpretation

The governing rule [COMP-OP-002](08-establishing-model-authority.md#COMP-OP-002) now belongs to its dedicated chapter. The following explanation retains this operation example's local consequences.


**Explanation.**

Our first record sketch is:

```text
declaration: operation p owned by this theory
arguments:  [B]             result: B
domain:     x = False       context: [x : B]
interpretation: B ↦ Bool; p ↦ {(False, True)}
```

After formation, the table is complete and well sorted. Whether it satisfies the declared domain and laws remains to be established. If the `p` reference points to no declaration, the compiler rejects the record; it cannot reinterpret the missing declaration as the intentionally missing `True` row.

<details><summary>Provenance and language correspondence</summary>

`algebra` LA-02–LA-05; `kernel_addendum` K-01, K-02; `storage_addendum` ST-01. See [LANG-OP-003](../language/08-theories-models-and-interpretations.md#LANG-OP-003).

</details>

## Derive both questions from authoritative inputs

The governing rule [COMP-OP-003](08-establishing-model-authority.md#COMP-OP-003) now belongs to its dedicated chapter. The following explanation retains this operation example's local consequences.


**Explanation.**

**The two questions.** For this operation, the generated checks are:

1. `D_p(x) ⇒ Defined(p(x))`: every input admitted by the declared domain has a mathematical result.
2. `Defined(p(x)) ⇒ D_p(x)`: every input with a mathematical result is admitted by the declared domain.

**The four rows.** The F05 reference method checks each implication with `x=False` and with `x=True`. Two implications, each checked at two Boolean values, give four rows.

**Why both pass.** At `False`, the domain condition and definedness both hold. At `True`, neither holds. Neither implication has a case where its starting condition holds but its required conclusion fails. Both implications therefore hold for the declared domain.

Substituting the empty domain makes the reverse implication fail at `False`; substituting all Bool makes the forward implication fail at `True`. The [language table](../language/08-theories-models-and-interpretations.md#LANG-OP-003) shows why omitting either check changes the operation being admitted.

<details><summary>Provenance</summary>

`algebra` LA-03, LA-05, LA-06; `kernel_addendum` K-02–K-05.

</details>

## Establish satisfaction using the selected evidence policy

The governing rule [COMP-OP-004](08-establishing-model-authority.md#COMP-OP-004) now belongs to its dedicated chapter. The following explanation retains this operation example's local consequences.


**Explanation.**

The result might say that the model satisfies its obligations. The witness explains why; the validation receipt records which checker accepted it under which trust policy; execution evidence records whether this actual attempt completed. Sharing storage among those records is possible. Substituting one responsibility for another is not.

For our example, accepted complete finite evidence establishes model satisfaction. Code that implements `p` has not yet been checked merely by completing this mathematical step.

<details><summary>Provenance</summary>

`TARGET-CHECK-003`; `algebra` LA-06, LA-11; `kernel_addendum` K-05, K-06; `storage_addendum` ST-03.

</details>

## Connect code to the mathematical operation

The governing rule [COMP-OP-005](10-checked-transformation-and-consumption.md#COMP-OP-005) now belongs to its dedicated chapter. The following explanation retains this operation example's local consequences.


**Explanation.**

The constant-`True` implementation can match our operation on `False`. Its ability to return something on `True` supplies no permission to call `p(True)`. The selected local reference uses bounded finite checks. A broader realization would require whatever separate admitted method can establish its complete guarantee; the finite example establishes no general code-to-model bridge.

Example cluster `EX-F05-USE` includes a checked-wrapper control. Under the current selected increment it is **unsupported** pending its own contract. Conditionally, after such a contract were admitted, its `True` case would follow the wrapper's specified semantics. This is not an alternative way to accept the rejected partial-operation call today.

<details><summary>Provenance and language correspondence</summary>

`algebra` LA-08–LA-10; `charter_addendum` CH-04; `primitive` §§2–6; `TARGET-CORE-002`, `TARGET-EFFECT-003`. See [LANG-OP-008](../language/05-effects-failure-and-continuations.md#LANG-OP-008).

</details>

## Bind the model and the actual call

The governing rule [COMP-OP-006](09-specialization-witnesses-and-erasure.md#COMP-OP-006) now belongs to its dedicated chapter. The following explanation retains this operation example's local consequences.


**Explanation.**

The selected-use sketch is now `this model; this p; argument False; this live context; established D_p(False)`. Keeping the model fixed and changing the argument to `True` changes the domain question. Keeping the argument fixed and changing the model also changes the question. Neither can reuse a proof just because the result payload looks similar.

**Worked example — retain the caller/body connection.** In the language chapter's `EX-CONDITIONAL-USE` sketch, checking the body of `g` under its admitted `x = False` precondition supplies scoped authority for `p(x)`. At each call, checked instantiation connects the caller's actual argument to that formal context. The caller discharges the obligation or retains an admitted transfer in its own contract; an unresolved arbitrary argument cannot pass as already authorized. Erasing runtime evidence does not remove this compiler-side connection. This explains the conditional contract, not current source support or a new specialization rule (`generic` G-02, G-04).

<details><summary>Provenance and language correspondence</summary>

`TARGET-ALG-003`, `TARGET-ALG-004`, `TARGET-PIPE-004`; `algebra` LA-08, LA-10; `kernel_addendum` K-08. See [LANG-OP-005](../language/09-generics-and-staged-requirements.md#LANG-OP-005).

</details>

## Retain the reason for an erased proof

The governing rule [COMP-OP-007](09-specialization-witnesses-and-erasure.md#COMP-OP-007) now belongs to its dedicated chapter. The following explanation retains this operation example's local consequences.


**Explanation.**

At this point the executable call need not carry a proof value. Compiler-only authority still connects it to the selected interpretation, realization and actual argument. Passing a “no runtime proofs” check cannot repair missing domain authorization.

Runtime discriminators or resource-state values needed by an outcome contract are computational information, even when static proof justifies them; [Modules §6](../language/06-modules-and-interfaces.md) gives the decisive case. Producer/validator allocation belongs to the [selected-F05 erasure account](03-establishing-callable-authority.md); its open allocation question cannot defer G-01/G-04 obligations.

<details><summary>Provenance and language correspondence</summary>

`TARGET-PIPE-003`–`TARGET-PIPE-006`; `algebra` LA-10. See [LANG-OP-010](../language/09-generics-and-staged-requirements.md#LANG-OP-010).

</details>

## 8. Follow operational and usage authority into Effects

The audit/signing contract is owned by [COMP-OP-008](05-preserving-effects-and-continuations.md#COMP-OP-008). Its operational and usage guarantees are the next prerequisites after the semantic predecessor.

**Explanation.**

Mathematical correctness did not answer whether the particular computation duplicates a value without permission or changes recoverable-failure order. These audits answer their own questions before the result becomes eligible for target binding. The current implementation's stop is recorded in the baseline.

<details><summary>Provenance</summary>

`TARGET-PIPE-007`–`TARGET-PIPE-010`.

</details>

## Record a checked optimization disposition, including no change

The governing rule [COMP-OP-011](10-checked-transformation-and-consumption.md#COMP-OP-011) now belongs to its dedicated chapter. The following explanation retains this operation example's local consequences.


**Explanation.**

**Fixed input.** `EX-OPTIMIZATION-DISPOSITION` starts from the same exact valid semantic input throughout. That input is target-signed, callable-materialized, effect-audited and usage-audited.

**Search disabled.** The optimizer can retain that input.

**Search interrupted.** The optimizer can retain the input only if that exact valid input is still available.

**Candidate transformed.** Fresh audits alone do not establish `Transformed` authority. The required source-to-candidate correspondence must also be established.

These are target behaviors. Describing the O0 route does not move today's production stop or imply that a sophisticated optimizer is needed for the first executable preview.

The branch example `EX-DOMAIN-HOIST` in the [language chapter](../language/07-operations-definedness-and-failure.md) explains one preservation obligation inherited here. A compiler cannot speculate an otherwise unauthorized `p(True)` call merely because realization made no off-domain correspondence claim. Candidate validity and source-to-candidate correspondence must both hold; freshly checking the transformed graph does not waive the original branch-scoped authority.

For a categorical law, identify its category, morphisms and equality before proposing an executable rewrite. In `EX-LAW-SETTING`, the familiar mathematical projection equation does not authorize removing a strict computation that reports checked failure. A useful proposed law catalogue would separate the mathematical statement and interpretation premises from executable correspondence and exact use conditions. MasterGraph can retain the general theorem without certifying every similarly shaped computation. No global “categorical rewrite” bucket, law family or optimizer permission is added here.

The [preservation owner, §4](02-preserving-evaluation.md) supplies the weak/strong-observation and matched-intermediate composition conditions. Here, candidate validity, strategy rationale and correspondence evidence remain distinct.

<details><summary>Provenance</summary>

`TARGET-PIPE-011`, `TARGET-CHECK-008`; `kernel_base` SEM-OPTIMIZATION-AUTHORITY-001.

</details>

## Realize representation, ownership and execution

The governing rule [COMP-OP-012](10-checked-transformation-and-consumption.md#COMP-OP-012) now belongs to its dedicated chapter. The following explanation retains this operation example's local consequences.


**Explanation.**

This explains the order: semantic audits, target binding, checked optimization disposition, representation, physical ownership, LIR and legalization, execution. Private computations may be combined or reused only when their owning contracts still establish the required boundaries and applicability. Merely having backend code available cannot supply an earlier missing audit.

<details><summary>Provenance</summary>

`TARGET-PIPE-012`–`TARGET-PIPE-017`; `TARGET-SEM-009`.

</details>

<!-- rule:COMP-OP-009 -->
<a id="COMP-OP-009"></a>
## 11. Report what checking actually established

In the selected local evidence policy, `False` requires admitted negative evidence, here exact finite evaluation. `NotEstablished` means positive proof was not established; `AdmissionRejected` means deterministic unsupported/malformed policy input; `ExecutionInterrupted` means work did not finish. None supplies the missing call permission.

More generally distinguish validated answer, established incompatibility, rejected evidence, insufficient precision, deterministic admission limit and execution interruption. An unestablished answer yields no successful relying successor. Qualified abstraction-level negatives do not establish stronger concrete-program claims.

Selected local checking work uses one root budget, including subordinate work. Required reservations/checks precede bounded events. Missing metrics are not measured zero. Operational limits, deterministic admission limits and runtime-observable quotas have separate contracts.

Semantic report content is distinct from execution receipts. A handled interruption records incomplete state and available performed work. Catastrophic process/OS loss may prevent a receipt; it cannot be fabricated afterward. Missing required completion evidence blocks that attempt's acceptance, not previously published immutable authority.
<!-- /rule:COMP-OP-009 -->

**Explanation.**

The outcome cluster `EX-INCOMPLETE-CHECK` fixes the exact admitted F05 model, current certification, complete interpretation content, context, domain formula and argument valuation. Under the selected exact finite policy it asks reviewers to distinguish admitted positive evidence, admitted negative evidence and an interrupted attempt. Evaluating an uncertified candidate alone would not supply this admitted-model query authority. A correct expected answer in someone's notes does not turn the third attempt into either of the first two.

Mathematical satisfaction, required profile support and this attempt's acceptance are separate questions. Under TARGET-CHECK-007, rejecting a witness or reporting insufficient precision does not establish invalidity of the source. Nor does that outcome satisfy a profile's required positive case. Handled interruption records what the run actually did; catastrophic loss may leave no receipt. An OS kill alone diagnoses neither semantic falsity nor a compiler defect.

<details><summary>Provenance</summary>

`TARGET-CHECK-007`, `TARGET-PIPE-018`; `algebra` LA-08, LA-11; `kernel_addendum` K-06; `storage_addendum` ST-04.

</details>

<!-- rule:COMP-OP-010 -->
<a id="COMP-OP-010"></a>
## 12. Publish only the established phase authority

Phase publication exposes one complete validated successor or none. It binds exact source relationships, validated reports, evidence applicability and successor identity. Failure mutates no shared or previously published authority. A consuming implementation need not return its predecessor on failure.

Candidate semantic content can be stored separately from certification but cannot enter an admitted-model index before certification succeeds. Certification is not realization or blanket permission for a later phase. Cache membership, storage location, archive signature and digest do not replace authorization.

A digest match is only an index hint within a verified identity domain. Compare canonical content there and reject unequal content under one digest. Equal payload cannot merge distinct declaration, occurrence, specialization, evidence or other authority/provenance identities.
<!-- /rule:COMP-OP-010 -->

**Explanation.**

The Boolean example can now contribute exactly the model, realization and use authority actually checked. Neither a forged wrapper nor an interrupted attempt supplies those guarantees. Here **phase publication** means exposing a validated successor to compiler consumers. A **graph/root commit** and a **public release** are different actions with their own contracts.

At such a boundary, source references should name the rule its output permits consumers to rely on, while an ADR supplies rationale and exact-source checks supply assurance. An accepted architectural direction alone is none of those publication guarantees. The [decision-link conventions](../../../adr/README.md) describe this separation without duplicating the rule in implementation comments.

<details><summary>Provenance</summary>

`TARGET-SEM-010`, `TARGET-CHECK-002`, `TARGET-CHECK-008`, `TARGET-PIPE-018`; `storage_addendum` ST-01–ST-03.

</details>

Next: [Theories, models, and interpretations](../language/08-theories-models-and-interpretations.md)
