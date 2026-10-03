# Reading Loom architecture decisions

Working documentary conventions for the existing [decision registry](../architecture-decisions.toml) and [traceability pilot](001-specification-traceability.md). This addition selects no language semantics or implementation strategy. Existing decision records and accepted snapshots retain their exact bytes and scope.

## A decision explains a choice; a rule governs a claim

Three links answer different questions:

| Relationship | Meaning | Does not establish |
|---|---|---|
| Normative dependency | Exact definitions/rules governing an obligation | Why one implementation strategy was preferred |
| Decision rationale | Context, alternatives and reasons for a design | Semantic adoption, publication permission or implementation correctness |
| Assurance evidence | A named check of an exact implementation claim and source subject | Unchecked properties, other snapshots or stronger observations |

An ordinary chapter link is navigational. An authority-bearing relationship names its role, exact revision and scope. Keep code references aimed at canonical requirements; an ADR explains the selected approach. Tests name the claim they exercise. Do not replicate normative prose in every helper comment. Begin with authority-producing boundaries—semantic publication, evidence admission, specialization, optimization disposition, legalization and backend entry—when source annotation work is separately authorized. No source annotations are changed by this documentary revision.

The current pilot uses stable requirements and `impl:` markers. Retired section-number annotations and historical PSG/MG lookup advice are not restored. Resolving a marker proves only that the reference resolves; its implementation still needs the owning validation/evidence. Compiler mathematical MasterGraph infrastructure is not a dependency of maintaining design history.

## One authored direction, generated reviewer links

The registry remains the authored index. New bounded records use flat fields compatible with its current reader. `governed_by` uses suite source keys plus exact clause IDs; `governing_source_pins` names each source's SHA-256. The reviewing assembly binds the registry and the ADR document bytes. `affected_rules` and `blocks_transitions` identify readers and the precise transition affected; neither creates a normative dependency. The checker derives reverse links from these forward records, instead of maintaining a second editable rule-to-decision index.

For the v1 traceable records, each ADR has exactly one line beginning `Registry identity: `, followed by its registry ID and a period (optional status prose may follow). The checker requires that explicit identity to agree with the registry entry; an ordinary prose mention is not a declaration. It also resolves the prefix of each `blocks_transitions` entry, such as `T04:early-erasure-implementation`, against the ID rows in the transition account's Comparison view. The nonempty suffix is a reviewed scope label, not a validated activity ID or scheduling object. These checks establish links, not blocker completeness or semantic readiness.

When governing document bytes are available in the checkout or bundled review inputs, their exact pins and cited heading existence are checked too. Missing portable governing bytes remain explicitly pins-only. Neither heading existence nor a resolved link validates the interpretation of a clause.

The relationship vocabulary also permits `motivates` (a proposed amendment), `put_into_effect_by` (an explicit scoped act), `claims_to_realize` (an implementation claim), `evidence_checks` (evidence for that claim), and `supersedes` (a scoped replacement). Empty implementation/evidence/effect links mean none is recorded, not that implementation passed. New records currently instantiate only governing/rationale/affected-scope links; no implementation claim or supersession is asserted. Rich implementation/evidence and supersession records require their exact contracts before automated consumption; the documentary checker must not pretend to validate nonexistent evidence.

The legacy registry's `authority` field points to the decision record, not necessarily governing semantic authority. For these new `ResearchOnly` entries, `decision_state = "Open"` explicitly says no alternative has been selected. `effect` records the absence of semantic or implementation authorization. Historical `Adopted` labels retain their existing meanings; they are not reinterpreted by the added fields. The existing xtask parser ignores these extension semantics; the suite's bounded documentary checks check their declared structure and pins, not semantic truth.

## Effect and supersession have scope

Selection of an architecture, adoption of a semantic amendment, task authorization, implementation confirmation and conformance evidence are distinct facts. One precise owner document may perform several acts; an unqualified “accepted” label performs none by inference. An implementation-only choice can leave language semantics unchanged. Evidence of implementation is not automatically formal verification.

A supersession names the replaced decision/clause, authority revision, affected profiles and lane, effective act, and retained scope. A successor serialization decision cannot retire a predecessor encoding contract in an unaffected frozen lane. Preserve exact accepted snapshots; a current index can describe their later scoped status. A changed premise calls for reassessment, not automatic revocation or rewriting of prior authority.

## What an open decision blocks

| Kind | Unsettled question | Potentially blocked transition |
|---|---|---|
| SemanticChoice | Which behavior is permitted? | Adoption of that semantic replacement |
| ImplementationContractAllocation | Which producer/validator establishes an existing required claim? | Implementation of that boundary |
| ValidationGap | Does a proposed method establish its advertised guarantee? | Admission of that method or conformance claim |
| SchedulingChoice | When is already-defined work undertaken? | Its planned milestone, not an existing rule's meaning |

These kinds describe decisions, not four new gates. Empty rule `open_semantic_dependencies` does not resolve them. Resolving an allocation can remove its named implementation blocker, but neither changes unrelated rules nor supplies task authorization or all other prerequisites.

Keep each significant ADR short: question and constraints; alternatives and decisive counterexample; selected option or explicit open state; exact scope and confirmation still required; premise that would justify reconsideration. Ordinary wording corrections belong in review notes, not a new ADR.

Current open records: [selected F05 erasure](002-selected-f05-erasure-allocation.md), [public outcome information](003-public-outcome-information.md), [application order](004-application-evaluation-order.md), [sort refinement and intersection](005-sort-refinement-and-intersection.md), and [declared usage restriction](006-declared-usage-restriction.md). They are proposals for review, not newly adopted semantics.
