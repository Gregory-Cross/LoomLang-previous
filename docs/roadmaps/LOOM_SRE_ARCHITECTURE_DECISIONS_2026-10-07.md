# SRE architecture decisions — 2026-10-07

**SOURCE — recorded owner decisions. This repository addition awaits independent review. All proposed compiler, importer, SRE and LoomLab controls are NOT RUN.**

## Decision and authority

**SOURCE — three exact SRE selections, 20:44 CT.** At 2026-10-08 01:44:25.058 UTC, the owner answered:

| Decision | Exact question | Exact selected answer |
| --- | --- | --- |
| OD-SRE-1 | Where should SRE's search run? | “Outside the compiler (Recommended)” |
| OD-SRE-2 | What may SRE produce? | “Facts with permitted uses (Recommended)” |
| OD-SRE-3 | What language for the first working SRE search? | “Loom goal, labelled prototype ok (Recommended)” |

The questions are in session `05db4389-6c9f-4205-80ce-f7b1bc844d93`, original line 44278; the answer is at line 44280. Their raw-line SHA-256 values, excluding only the final LF, are respectively `c6f2e63f0225b464078156fff726ec634e0a480c571a8f1b94182350543f7f2b` and `217c098695f7f71481cab1eca00ee68a92a68074cbeb15bd4c1db45a71ab83e5`. The answer links to the question's assistant UUID and AskUserQuestion tool ID. The supplied two-record extraction has SHA-256 `e59d9656951ea41a5d6f10fd4e400a5c5e108f56f95baeb85791cf54fc789475`.

**SOURCE — OD-SRE-4 was answered earlier, 20:29 CT.** At 2026-10-08 01:29:33.294 UTC, the owner wrote exactly:

> That Lean import plan sounds good, we can get started on that while we wait for the webchats

This is original line 44077 of the same session, a queued human message delivered during the running turn, with raw-line SHA-256 excluding final LF `f9c308669a74171876c350befa285032238c184c5245eb5c5c304b4d87139e4b`. The record identifies human origin and a human turn; it is not the coordinator's later paraphrase. The preceding staged-import explanation at line 44017 has raw-line SHA-256 `8b6879a6bfc6d6559cfea09e65cc7027253f83854b5b5083b2f93e2f6fcc80af`. The earlier consumer-led Mathlib explanation at line 43982 has raw-line SHA-256 `1d246d62ca5374221f1111ef66af5a1566ab5137fcf1fd1821edcea23074b260`. Both hashes use the same final-LF exclusion.

**SOURCE — preserved authority bytes.** The five-record extraction retains original lines 43982, 44017, 44077, 44278 and 44280 in that order, byte for byte including their final LFs. Its SHA-256 is `6b7091be74a2bbc5184a6ff8629d4de3b5bd601ed9a4e9a71fad7562914d886c`. These owner records supply authority; matching routing cards, coordination state and paper recommendations do not.

Owner-record copy: `C:\Users\grego\.codex\reviews\2026-10-07-CODEX-D-SRE-DECISION-RECORD\inputs\authority\owner-record-2026-10-07-sre-architecture-decisions.jsonl`.

## OD-SRE-1: external search; compiler-owned checking and fallback

**SOURCE — selected option meaning.** “A separate program, eventually written in Loom. The compiler keeps a semantic export, a small trusted checker and the exact-original fallback.”

This selects external SRE search rather than search inside the compiler process. The compiler owns the semantic export, the small trusted checker for results it consumes, and the exact-original fallback. Search does not become a trusted source of compiler semantics merely because it runs in Loom.

**SOURCE — fallback meaning, 2026-10-08:** [D4](LOOM_PLANS_ROUND_DECISIONS_2026-10-08.md#d4-funded-fallback-within-an-explicit-envelope) selects funded completion of the ordinary route within an explicit envelope; optional work spends only admitted surplus after reserving continuation, cleanup and overlapping workspace. This policy is not an implemented guarantee.

**INFERENCE — remaining engineering choices.** The answers do not freeze a transport, serialization, service, process-isolation mechanism or concrete capability profile. Those require a bounded design for an actual consumer. Moving search outside does not discharge the existing checking, admission, audit, resource or recovery obligations.

## OD-SRE-2: checked facts with explicit permitted uses

**SOURCE — selected option meaning.** “Checked relationships a solver can use, such as certified bounds (may prune) and conditional plans, as well as code replacements. Each is labelled with what it may be used for; a heuristic may only reorder work.”

The SRE product contract includes checked relationships, certified bounds and conditional plans as well as code replacements. A certified bound may support pruning within its checked scope; a heuristic may only reorder work. Each result carries its permitted use. A relationship is not automatically permission to replace compiler code.

**INFERENCE — consumption remains specific.** The eventual consumer must check the result's subject, assumptions, evidence and permitted use against its own obligations. Mathematical validity does not by itself establish target arithmetic, failure, ownership, effects or executable correspondence. This decision adopts no new theorem-trust method, axiom policy, approximation mode or compiler admission rule.

## OD-SRE-3: the real search is written in Loom

**SOURCE — selected option meaning.** “The real SRE is written in Loom. A clearly labelled Rust/Python reference prototype may come first under its own approval; it is never presented as the result.”

Loom remains the destination language for the real SRE search. A Rust or Python reference prototype may precede it only under separate approval and with its partial status clearly labelled. This record supplies no such prototype approval and does not commission an implementation. A host prototype cannot be presented as the real Loom SRE, a LoomLab controller or a completed public result.

## OD-SRE-4: staged, consumer-led Lean/Mathlib import

**SOURCE — approved plan and retained goals.** The owner's earlier answer approves beginning the staged import plan. Import proceeds in checked slices driven by useful consumers; whole-Mathlib breadth and the Lean-to-Loom transpiler remain long-term goals. Whole-library ingestion is not a blanket gate before the first narrow SRE experiment.

The explained sequence is: pin an authentic Lean exporter and Mathlib/Batteries versions and preserve an original export; build a decoder that preserves every field; extract and check Semigroup, then Monoid; make those results searchable for SRE; expand toward the full library; develop the executable Lean-to-Loom transpiler later. Broader preservation, supported mathematical extraction and executable source translation remain distinct claims.

**INFERENCE — fidelity and realization stay separate.** An unsupported declaration must remain identifiable rather than silently becoming a successful import. Imported theorem metadata is not target executable evidence. Concrete producer pins, extraction profiles, storage accounts, size measurements and executable correspondence belong to their separately bound work; this architecture record selects no capacity increase or compiler prerequisite.

**SOURCE — first capture is operational context only.** The same answer at line 44280 also selected exactly “Yes, first capture (Recommended)”. Its selected description is: “Install and run the first capture only. The optional rebuild cross-check (another ~0.5 GB and up to 2 hours) waits.” That approval concerns the named first Lean capture, not a second answer to OD-SRE-4 or general implementation authority. This paper record performs no installation or capture and grants Codex D no authority to run them. The optional rebuild remains outside that first-capture approval.

## Unchanged boundaries and the public-demo criterion

**SOURCE — retained scope.** SRE remains optional, LoomLab remains external, and the ordinary compiler remains useful and independent without either. The existing Foundation/compiler critical path and its prerequisites are unchanged. Neither full Mathlib import, an executable transpiler nor an SRE demonstration becomes a new Foundation prerequisite. Existing limit decisions, compiler contracts, topology restrictions, admission and audit boundaries retain their separate authority.

**SOURCE — public deferral remains in force.** `docs/roadmaps/LOOM_LOOMLAB_DEMO_DEFERRAL_2026-10-07.md` records the owner-selected “Defer; new to system (Recommended)” answer: “SRE derives and checks a structure-to-algorithm connection it wasn't given, on real problems. New-to-mathematics is a stretch goal.” These architecture decisions do not reopen the public demo, choose a public problem or date, or weaken that bar. The small tile game stays internal and waits for the checked compiler path. The no-early-LoomLab-loop boundary remains. S5 stays closed at its reviewed paper scope and parked, with no S5 R3 started here.

**PROPOSED — completion criterion, with D91-N1's attribution preserved.** Actual checked use by an identified consumer, including compiler use where compiler benefit is claimed, remains the scoping/assumptions packet's proposed completion criterion. The exact consuming profile and mechanism are still to be selected. The owner chose public deferral and the new-to-system bar; that answer did not independently require a particular optimizer-consumption mechanism for every relationship product. A paper analysis or prototype is not an executed public result. All controls for this proposed criterion are **NOT RUN**.

**PROPOSED — first contract remains paper.** Codex A's F6 conditional-forest outline is a reviewed paper proposal, not a first implementation or public-demo selection adopted by these answers. Its pilot dimensions, evidence rules, consumer/profile fit and concrete controls still need binding. All proposed controls are **NOT RUN**.

## Bound paper inputs and review boundary

**SOURCE — retained input identities.** These external packages supply context at their exact sealed scopes:

| Paper package | HANDOFF SHA-256 |
| --- | --- |
| `2026-10-07-CODEX-A-SRE-ASSUMPTIONS-REVIEW` | `91e3249af94ed772a2cda7ee758f3ee91f15bab9dd2cdd15e9b0e0430aab1324` |
| `2026-10-07-CODEX-D-REVIEW-SRE-ASSUMPTIONS` | `f705551c6fae373d3fe940d828207fc598159622b603297541784e2e533f9c10` |
| `2026-10-07-CODEX-D-LEAN-IMPORTER-RECOVERY` | `8bcd20675aac728a1b65d2a5fba34c6b0514f3d5a958fdadbb9aa80b62e4ad87` |

Codex D's D91 verdict independently reviews Codex A's outline. It does not independently approve D's own importer research or this record. The importer research has bounded historical coverage and establishes no supplied bound end-to-end Lean-to-current-MasterGraph success; it does not prove that no historical importer ever worked.

This paper addition records the selected architecture without authorizing implementation, installation, a limit change, compiler phase advancement or public execution. Codex C independently reviews the exact postimage and forward patch before Claude B applies and commits the record. The author does not approve its own work. All proposed compiler, importer, SRE, bridge, recovery and public-demo controls remain **PROPOSED / NOT RUN**.
