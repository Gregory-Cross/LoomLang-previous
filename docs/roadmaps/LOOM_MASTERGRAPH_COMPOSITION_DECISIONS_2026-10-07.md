# MasterGraph composition decisions — 2026-10-07

**SOURCE — recorded owner directions; outside documentation draft awaiting independent review.** This record does not adopt a successor schema or accept an implementation. All proposed compiler, importer, migration, SRE, SSG and PSG controls are **NOT RUN**.

## Authority and exact source bindings

**SOURCE — owner records.** The quotations below were checked against the original physical lines of session `05db4389-6c9f-4205-80ce-f7b1bc844d93`, including the question/answer links and the human origin of queued messages. Question wording and option descriptions supply context; an unselected option is not an owner decision. The dispatch card is routing only, and coordination state is operational only.

Original session source: `C:\Users\grego\.claude\projects\c--Users-grego-Loom-release-repair\05db4389-6c9f-4205-80ce-f7b1bc844d93.jsonl`; line numbers below refer to this original session, not to positions in the excerpt files.

**SOURCE — preserved excerpt files and their full-byte SHA-256 bindings.**

| Owner-record source | SHA-256 |
| --- | --- |
| `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-10-07-mastergraph-composition-lean-id-cc-mods.jsonl` | `90e4daa333990663285fdf12eec7e5b60684eadf7c38fc771fd6de54bf5419fe` |
| `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-10-07-ssg-psg-message.jsonl` | `c6ed66cd20fce5e0b626e7873c49a7c2c6eb0b0e003ba8211ecf6ca54d700820` |
| `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-10-07-mastergraph-four-choices.jsonl` | `7c74939efea67a11f5a5fb8be3a62d85cba3e3a9ebc31674f42a53acd7806e6c` |
| `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-10-07-mastergraph-q2-compiler-option.jsonl` | `63d66dc9819e07d6d22e5871d73359d4c10d71941e32df64f4bae715de9dae26` |
| `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-10-08-mastergraph-default-exact.jsonl` | `1d38eacdc7b96c5b2f6499cc822d21a539bbda2c47e159f907182f3d58699b58` |

**SOURCE — original raw-line bindings.** These SHA-256 values exclude only the final line terminator; the retained package copies also bind the exact bytes including that terminator.

| Original physical line | Role | Raw-line SHA-256 |
| --- | --- | --- |
| 45591 | question context | `c1e05d0f47f31332d042b2241d8eecf488503fedf1e252ac921460d5fafca572` |
| 45596 | owner answer | `45c59e589d68bd2135c685038ce13a33dc699cc6ddceb33842469b5b23cebac3` |
| 45653 | question context | `a4b7b9a4b82b2332aa6578490599fa46ce9eaed97c9bf1da2ddc8bb0b73f19b1` |
| 45660 | owner answer | `53947c612da1707767a3748f2d89b07f7875ff7626e02334daf1b930e5f73571` |
| 45669 | question context | `7ec16428d2c5a2373e55eead5283793fa8836ced07968d4972b6680ad41fb8c8` |
| 45675 | owner answer | `dfdf099485e155eaf9cb231e56943fb3e4da4a7e3f6b06561249ee45324d2fee` |
| 45712 | queued human message | `fd834fcd9c60ab515625f97485d4dbc69395da9839ff540c4926abdf503c0fc7` |
| 46914 | question context | `61d284315f41cd34f70f3f813d73f82e1312add371214fd5536bb2fb38a409ff` |
| 46915 | owner answer | `85ea4a00f1231a03a789fa7c4d219808106f6d5ac9904b1b5147bfd2612aa4c7` |
| 46929 | queued human message | `b698c3bcf62ef012cef9b4a56d79845552e6c7a334cbd5234b6552991d2ed61b` |
| 47513 | question context | `7eec95e959a1488da610f9a7416f5a440804ac59713043cd2b49efe0aa4502f4` |
| 47515 | owner answer | `901e0baf0e915d5078995c2ac0cd40d9a40f2481dc63502481dcaa67c20bf689` |

**SOURCE — ordering.** The four selections at original line 46915 were recorded at `2026-10-08T04:20:46.005Z` (23:20:46 CT on October 7); the compiler-option refinement at line 46929 followed at `2026-10-08T04:21:06.195Z` (23:21:06 CT). That later message refines Comparison only.

## OD-MGC-1: no inheritance in MasterGraph or Loom

**SOURCE — original line 45596, answering the question at line 45591.**

Exact question:

> Monoid has two parents in Lean (Semigroup and MulOneClass), but MasterGraph stores one parent per extension. What should this first slice do?

Exact owner answer:

> All I know is that the mastergraph is compositional and lean does inheritance we can't let inheritance get into MG/Loom anywhere. could you explain these options more

**INFERENCE — plain meaning.** Keep inheritance out of MasterGraph and Loom entirely, anywhere in either.

**INFERENCE — scope.** The owner requests clarification and rejects inheritance, rather than selecting either parent-based option offered in that question; the next answer states the constituent-only direction more explicitly.

## OD-MGC-2: structures are composed directly of constituents

**SOURCE — original line 45660, answering the question at line 45653.**

Exact question:

> Monoid has two parents in Lean that share `mul`. For this first Lean slice, how should MasterGraph hold that? Both options keep inheritance out.

Exact owner answer:

> "The snag. Lean's Monoid has two parents that share a part, since both contain mul, but a MasterGraph extension records only one parent." am i just debating semantics or is the master graph design not how I envisage, like there should be no edge in the master graph between monoid + semigroup, it should just be structures are composed of their relations/operation/laws/sorts any other constituents, no edges between structures that is inheritance?

**INFERENCE — plain meaning.** Define each structure by its constituent sorts, operations, relations, laws and other constituents, without edges between structures.

**INFERENCE — scope.** A renamed edge, generic payload or reused identifier must not reintroduce inheritance or a structure-to-structure relation into the successor definition; exact representation remains the Stage A contract work.

## OD-MGC-3: export-level Lean identity for now

**SOURCE — original line 45596, answering the question at line 45591.**

Exact question:

> Lean import: how should each imported theory be identified for now?

Exact owner answer:

> By its export file (Recommended)

**SOURCE — selected option description.**

> Tie each theory to the exact Lean export it came from, clearly labelled as export-level identity. Per-file identity can come later.

**INFERENCE — plain meaning.** Identify an imported theory by the exact Lean export that supplied it, clearly labelled as export-level identity.

**INFERENCE — scope.** This does not select per-file identity, erase declaration provenance, identify different occurrences solely by equal content, or fix the successor key grammar.

## OD-MGC-4: fact-layer instinct remains a hypothesis

**SOURCE — original line 45675, answering the question at line 45669.**

Exact question:

> In your picture, structures are only compositions of their parts. What happens to relationships between structures that SRE finds or the importer checks (e.g. 'a Monoid minus its unit is a Semigroup')?

Exact owner answer:

> I can't say why but my instinct is telling me  that seperate fact layer should be part of the SRE not the mastergraph? or is that silly? Or it almost seems like that's unecessary it should be able to query the purely constiuent compositional MG and answer the same question with minimal difficulty or like my gut says it could be faster without that fact layer if we do it right?

**INFERENCE — plain meaning.** Explore answering structure relationships from constituent queries or external SRE while keeping structure definitions purely compositional.

**INFERENCE — scope.** The wording is tentative: it selects neither offered storage option, promises no speedup or general decision procedure, and does not prohibit the consumed receipts subsequently selected at line 46915.

## OD-MGC-5: include Session and Program Structure Graph decisions

**SOURCE — queued human message at original line 45712.**

> there are also Session Structure Graphs and Program Structure Graph questions to answer at this juncture

**INFERENCE — plain meaning.** Consider Session Structure Graph (SSG) and Program Structure Graph (PSG) design alongside MasterGraph.

**INFERENCE — scope.** Their exact schemas remain OPEN; the composition direction must not be bypassed by moving structure edges or inheritance into either consumer graph.

## OD-MGC-6: retain consumed relationship receipts separately

**SOURCE — original line 46915, answering the question at line 46914.**

Exact question:

> Receipts: should a compiled program keep a receipt for each relationship it actually relied on (in its own evidence bundle, never in MasterGraph), so it can be re-checked later without re-running SRE?

Exact owner answer:

> Yes, used ones only (Recommended)

**SOURCE — selected option description.**

> Keep only consumed certificates in the Program Structure Graph's separate justification bundle; speculative search results stay in optional SRE storage.

**INFERENCE — plain meaning.** A program retains the relationship certificates it actually used in its separate PSG justification bundle so those uses can be rechecked without rerunning SRE.

**INFERENCE — scope.** Consumed certificates are checked evidence in that separate bundle, not structure edges or structure definitions; they do not become MasterGraph edges. Speculative search results stay in optional SRE storage, and the exact receipt encoding, checker and permitted-use contract remain to be specified.

## OD-MGC-7: both comparison modes, selected by compiler option

**SOURCE — original line 46915, answering the Comparison question at line 46914.**

Exact question:

> Comparison: what should the first structure comparison mean?

Exact selected answer:

> Try proofs too

**SOURCE — selected option description.**

> Make the core comparison also attempt to prove equivalent laws equal; slower and not always decidable.

**SOURCE — later queued human refinement at original line 46929.**

> on question 2 we can do both right, it can be a compiler option

**SOURCE — exact alternative at original line 46914, included by the later "both" refinement at line 46929.** This option was not selected at line 46915; the later message brings it in as the second mode.

> Same stated parts first (Recommended)

> Match parts and laws exactly, under an explicit renaming map. Proving differently written laws equivalent is a separate, checked SRE result.

**INFERENCE — plain meaning.** Provide exact constituent matching and proof-attempt comparison as modes selected by a compiler option, with the default specified by OD-MGC-10 below.

**INFERENCE — scope.** The exact mode matches stated parts and laws under an explicit renaming map; the proof-attempt mode may establish equivalence of differently stated laws through checked evidence. This is a direction for the future contract, not a claim that both modes are implemented. A failed, incomplete or exhausted attempt is not a proof of inequality or a usable equivalence. A compiler option does not move optional SRE search into the compiler or grant a new trusted proof, model-admission or executable-use policy.

## OD-MGC-8: isolate old hierarchy data behind offline migration

**SOURCE — original line 46915, answering the question at line 46914.**

Exact question:

> Old data: how should old hierarchy-style MasterGraph snapshots be handled?

Exact owner answer:

> Offline converter only (Recommended)

**SOURCE — selected option description.**

> Readable only through an isolated offline migration reader; otherwise rejected. Originals kept byte for byte.

**INFERENCE — plain meaning.** Preserve old hierarchy snapshots byte for byte and read them only through an isolated offline migration reader, with ordinary successor readers rejecting them.

**INFERENCE — scope.** This chooses no live compatibility adapter and accepts no converter; historical snapshots, provenance and evidence remain preserved, and an offline conversion must satisfy the separately reviewed successor contract before its output can be admitted.

## OD-MGC-9: begin with one Semigroup/Monoid-core slice

**SOURCE — original line 46915, answering the question at line 46914.**

Exact question:

> First step: what should be built first?

Exact owner answer:

> One small slice (Recommended)

**SOURCE — selected option description.**

> One versioned Semigroup/Monoid-core slice on the existing storage and checks, then the Lean G3 extraction into it.

**INFERENCE — plain meaning.** Build one versioned Semigroup/Monoid-core slice using existing storage and checks, then retarget Lean G3 extraction to that slice.

**INFERENCE — scope.** Reuse remains subject to the D96-F1 and D97-F1 holds below; no general graph store or broad Lean translation is selected as the first prerequisite, and this record approves no code patch or completed extraction.

## OD-MGC-10: exact by default, proof attempts opt-in per compile

**SOURCE — original line 47515, answering the question at line 47513.** The answer was recorded at `2026-10-08T05:03:49.286Z` (00:03:49.286 CDT on October 8).

Exact question:

> Which comparison mode should the compiler use by default (both are always available via the option)?

Exact selected answer:

> Exact by default (Recommended)

**SOURCE — selected option description.**

> Predictable cost, always answers; proof attempts are opt-in per compile with an explicit budget.

**INFERENCE — plain meaning.** Use exact comparison by default, with proof attempts opt-in per compile under an explicit budget. Both comparison modes remain available through the compiler option.

**INFERENCE — scope.** This fixes the comparison default, not a flag name, proof logic, trust profile, numeric budget or concrete checker mechanism. It does not accept an implementation or waive checking, admission, resource or permitted-use requirements. All proposed compiler-option controls remain **NOT RUN**.

## Decisions and work that remain OPEN

**SOURCE — unselected or not yet bound by these answers.** Recording the directions does not close the following work.

| Item | Status and required boundary |
| --- | --- |
| Exact successor contract | **ADOPTED as the Stage B target, 2026-10-08**; [MG-COMP-1 successor contract](../compiler/mastergraph-comp-1/README.md), reviewed R1 and owner answer at original line 48265. All 105 controls remain NOT RUN; no implementation acceptance, conformance, CURRENT routing or compiler phase advancement is claimed. |
| G3 R1 | **OPEN**; retarget extraction and receipts to the reviewed successor contract, preserving source fidelity and qualified scope. |
| Implementation | **OPEN**; no implementation acceptance or repository development authority is supplied here. |
| SSG/PSG schemas | **OPEN**; include their consumer contracts and separate justification/provenance roles without carrying structure edges or inheritance through reuse. |

**INFERENCE — D97 prerequisites remain.** D97-N1 requires occurrence-key roles and an independently reconstructible grammar, including equal-content/different-origin occurrences and slot multiplicity. D97-N2 requires field-total G3 dispositions, translated receipts and exact intended refusals. Preserve all six negative intentions and keep unsupported power/Nat material identifiable; a qualified Monoid-core view is not a claim to import the full Lean Monoid or to admit an executable model.

## Reuse and public-interface holds

**SOURCE — D96-F1 reuse hold.** Before relying on existing MasterGraph, Loom, SSG or PSG surfaces, explicitly exclude carrying structure edges or inheritance through reuse. The first-slice choice does not waive this hold or reorder the other consolidation priorities.

**SOURCE — D97-F1 inventory hold.** D97 identified the public serialized `MasterGraphEdge::ImplementationOf { implementation: StructureId, contract: StructureId }` variant in its captured `tools/master_graph_types/src/lib.rs:143`. Name its retirement or legacy isolation explicitly before the final successor specification or implementation patch, including formation, decoding and query authority; a generic payload or renamed surrogate does not discharge the hold.

**INFERENCE — review scope.** D97-F1 is an inventory omission, not a demonstrated runtime use, a predecessor-contract violation or a claim that the brief deliberately retained structure edges. Neither hold is discharged by this decision record; proposed rejection, isolation, reconstruction and negative controls are **NOT RUN**.

## Unchanged boundaries

**SOURCE — retained decisions and review scope.** `docs/roadmaps/LOOM_SRE_ARCHITECTURE_DECISIONS_2026-10-07.md` retains external, optional SRE search, compiler-owned checking and exact-original fallback. LoomLab remains external. The ordinary compiler remains useful and independent without either. The existing Foundation/compiler critical path, G1 order, no-search O0, private UL readiness, checking, admission, audit and separately selected limits retain their authority; these composition directions select no compiler cutover or phase advancement.

**INFERENCE — scope of the new directions.** Neither general MasterGraph redesign, full Mathlib ingestion, an executable transpiler nor an SRE/LoomLab demonstration becomes a new Foundation prerequisite. Historical MasterGraph data stays intact under OD-MGC-8. Existing public-demo deferral and the no-early-LoomLab-loop boundary remain; no public problem, date or loop is selected here.

**SOURCE — no schema adoption.** The successor design direction does not silently rewrite retained Charter, Kernel, schema, storage, normalized-IR, target, suite or model-evidence contracts. Coordinated amendments, exact review subjects and separately authorized migration remain necessary before a successor representation can govern implementation or consumption.

## Bound paper context and publication boundary

**SOURCE — exact context identities.** These previously verified packages are reused at their unchanged output seals; their paper conclusions retain their limited scope.

| Package | HANDOFF SHA-256 | OUTPUT_BINDINGS SHA-256 |
| --- | --- | --- |
| `2026-10-07-CODEX-A-MASTERGRAPH-COMPOSITION-BRIEF` | `ff90e6c8217c089cb66cf050a7af5a5a149b61d441a82b530be354f6f8ff39ea` | `09df464d79e82f52ecc1a3333fced3a0b5c215908df9622a1f8a09556d74151b` |
| `2026-10-07-CODEX-D-REVIEW-MASTERGRAPH-COMPOSITION-BRIEF` | `769ef158769337442f452851d850f3428f948d406be509106b9c29dfc8966a2b` | `7781aebfee07938a7a2509879152ea4197fc28d7837ceb8495e18c49db87c492` |
| `2026-10-07-CODEX-D-REVIEW-REDESIGN-CONSOLIDATION` | `86241ac5da7531dc389e50c612aceb9707c2a74b14ab34ae2d258942403c34a8` | `1170d87a96c399dd3172acea6a33368e622ea71941c3726dd9cd39659125856b` |

**SOURCE — author/reviewer separation.** Codex D supplies this single-file outside postimage and forward patch. Codex C independently reviews the exact record and patch before Claude B applies and commits them. The author does not approve its own work; no repository write, Git action, build, project test, author script, installation or migration is performed by this paper task. All proposed project controls remain **PROPOSED / NOT RUN**.
