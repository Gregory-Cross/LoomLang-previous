# Two-tier milestone bar — owner decision, 2026-10-12

## Decision and scope

**SOURCE.** The owner selected **"Two-tier bar (Recommended)"** at `2026-10-12T22:18:33.761Z` (17:18:33.761 America/Chicago). This is a general intermediate-milestone choice, not the offered S2a-only exception. It applies to intermediate commits such as S2a and later separately authorized S2b, loop and H1 milestones. It changes the timing of existing qualification acceptance; it supplies no code correctness, resource proof, executed test or stage/phase completion.

**PROPOSED exact installation; SOURCE adopted meaning.** An intermediate milestone commit remains **PARTIAL** until full acceptance and requires:

1. Current exact required measured tests and configurations green; correct unique discovery/owning cases; no new warning or shared regression. Preserve named inherited nonpasses and expected ignores.
2. Independent source review and, where the change has a memory plan, account review on the exact snapshot, covering changed or added paths, with no open bug. A concrete changed-path accounting error or hidden covered allocation blocks the milestone.
3. Independently checked first-status-before-required-cleanup and terminal order. A missing or incorrect required cleanup/order path is not deferred paperwork.
4. Exact identity/policy association, preservation, evidence reuse, writer/index/preimage and commit-time gates, plus explicit non-claims and an honest qualified-domain list, which may be **none**.

Full acceptance requires the complete applicable independently accepted qualification packet **before** a real-workload memory-safety/capacity/protection claim, an official demonstration, or calling a stage complete. Qualification-only gaps stay recorded for that boundary; they do not by themselves block a PARTIAL intermediate commit. No qualified positive capacity/protection claim follows from an unqualified milestone or a measured fixture result. The full packet is later, not waived.

## Exact owner question and answer

**SOURCE — verbatim question from the original AskUserQuestion record:**

> Claude E went through S2a's history. It had 5 real bugs. Every one was caught by building it, by the two independent code and memory-plan reviews, or by one cleanup-ordering check. On top of that came about 14 test-list mistakes and 6 rounds of qualification paperwork. The paperwork found no code fault, yet it kept S2a uncommitted from about 13:00 to now. Proposal: commit in-between milestones like S2a once (1) tests are green, (2) the code and memory-plan reviews have no open bug, (3) cleanup order is checked, and (4) it states what it does not yet claim. The full qualification paperwork would still be required, but only before we claim memory safety for real workloads, show the official demo, or call a stage complete. Which bar should we use?

**SOURCE — exact answer:** `Two-tier bar (Recommended)`.

**SOURCE — selected option description:** "Keeps every check that caught a real bug and moves the paperwork to where its claim is made. S2a can commit today once R8's build and reviews are clean. S2b, loops and H1 follow the same pattern."

**SOURCE bindings:**

| Operand | Exact value |
|---|---|
| Session | `05db4389-6c9f-4205-80ce-f7b1bc844d93` |
| Record extraction | `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-10-12-two-tier-milestone-bar.jsonl` |
| Whole extraction SHA-256 | `b8e4ba20c8c88656562f7326c66cbc0ab6f0995e40458658f11a357e353a9e0e` |
| Question UUID | `64c303e7-e1b8-4555-b3b3-22b2f8d4cc62` |
| Question raw-line SHA-256 | `135f2f5db65d136de9cb2d1ba8fe5771ee7789366bcc578ff3db963bddf4dec3` (4513 B) |
| Answer UUID / parent | `0feec24f-3809-428b-be86-173129a23ade` / `64c303e7-e1b8-4555-b3b3-22b2f8d4cc62` |
| Answer raw-line SHA-256 | `d7a32c1ed6b7483e145cd4c0224bb01d61df13de9527f3706d92ed1afe3a11d0` (4665 B) |
| Tool-use / returned ID | `toolu_01BWQKVYkNYM6e31o9gFXuBQ` |
| Answer timestamp | `2026-10-12T22:18:33.761Z` |

Raw-line hashes exclude only the line terminator; they do not reserialize JSON or strip content. The parent UUID, tool-result ID and exact question/answer map join. The external package retains the whole extraction and both raw lines; no self hash or approval receipt is written into this subject.

## Existing gates and the full-rule disposition

**SOURCE.** The historical S2a full rule is `C:\Users\grego\.codex\reviews\2026-10-12-CODEX-D-S2A-R7-FINAL-CONFORMANCE\COMMIT_RULE.json`, SHA-256 `8174e2008c7abbb010862d19d3a0bee0fa653b82d6c118806a398afa70b5ba35`. It has fifteen clauses and remains immutable historical evidence. The owner decision supersedes only treating qualification-only operands as prerequisites to a PARTIAL intermediate commit. Its complete qualification requirements remain required for full acceptance. This is a dated successor disposition, not a rewrite of that rule or its historical RULE NOT MET result.

**INFERENCE / PROPOSED applicability:**

| Original clause | Retained or later applicability |
|---|---|
| CR01 | Exact subject/whole-file identity stays at milestone; independently accepted full domain inventory belongs to full acceptance. |
| CR02 | Required exact discovery, nonzero unique selections and measured green/expected legacy ignore stay at milestone. No existing selection is dropped. |
| CR03 | Measured owning cases, intended first guards and truthful subcase results stay at milestone; complete independently packaged class/cut census is full qualification. An actual missing/wrong owning case is not a paperwork waiver. |
| CR04 | Full target/runtime/private policy association and stale/foreign identity refusal stay at milestone; no compact-only identity substitution. |
| CR05 | Ordinary/S1/shared preservation and applicable fresh regression evidence stay at milestone. |
| CR06 | Exact inherited nonpass/ignore dispositions and applicable full-suite comparison stay at milestone; no historical failure becomes a pass or is silently omitted. |
| CR07 | Exact legacy supersession/ignored membership and active replacement stay at milestone. |
| CR08 | Changed-path account defects block the milestone; complete all-domain category/holder/work/provider fit acceptance is full qualification. |
| CR09 | Changed/added-path account review and no new hidden covered allocator after entry stay at milestone; complete caller/SSA/family/ordinary-provider qualification is full acceptance. |
| CR10 | Every admitted first-failure/cleanup order and measured protected/final-release obligations stay at milestone; complete all-domain horizon/provider closure belongs to full acceptance. |
| CR11 | Current commissioned writer compilation/warnings and required exact measured tests/configuration/source bindings stay at milestone. Old passes do not transfer. |
| CR12 | Independent source/account reviews must have no open bug at milestone. Reviewers explicitly distinguish qualification-only holds, which stay open for full acceptance, from defects and absent changed-path review. |
| CR13 | Writer card, exact preimages/index/held-path preservation and commit-time authority stay at milestone; this package creates no writer dispatch. |
| CR14 | Explicit PARTIAL status/nonclaims and honest qualified-domain list (possibly none) stay at milestone; all nine mandatory in-domain dependencies remain at full acceptance. |
| CR15 | Any changed exact snapshot reopens its applicable review/evidence. No historical pass or acceptance transfers automatically. |

Reviewers explicitly classify an outstanding item as a defect, missing milestone evidence or qualification-only hold. Authors cannot erase an open finding by calling it paperwork or by narrowing a non-claim. Exact changed bytes need current applicable reviews and evidence. The rule does not authorize dropping any already-required test, ignoring a new failure, bypassing a first guard, or turning historical nonpasses into passes. Independent qualification census/body/case tables may remain on the full-acceptance track, but identity, correct selection and actual owning results remain checked at milestone.

## Preservation and precedence

**SOURCE adopted boundary / INFERENCE application.** The complete prepared-bound policy, actual runtime prefit/acquisition and protected cleanup requirements, all nine S2a non-claims, full-S1/full-S2 common and native obligations, no-loop/H1/loop entry gates, exact writer role and separate phase/publication authority remain. No cap, default, allocator/provider contract, source operation, identity grammar, contract pin or compiler behavior changes. Ordinary compiler/SRE/LoomLab architecture is untouched; this adds no new qualification program to ordinary compilation.

**Accepted-S2 entry tier — separate owner answer.** The owner selected **"Milestones count (Recommended)"** at `2026-10-13T00:07:46.506Z` (2026-10-12 19:07:46.506 America/Chicago). **Both S2a and S2b milestone commits** satisfy accepted S2 for exactly L1 application, H1-NL1 entry and the internal no-loop control. Each gate retains its own reviews and all other requirements; S2a alone does not suffice. This supersedes the R1 temporary FULL interpretation only for those named uses. Earlier cross-references to a selected gate cannot impose a second FULL version of the same prerequisite; defaults for other uses remain FULL. Full-S2 final actual postimages and the full qualification packet remain due before official demos, real-workload memory-safety/capacity/protection claims or stage completion. This answers the entry-tier question; it supplies no current milestone commit, evidence, profile, writer dispatch or execution acceptance.

**SOURCE — 2026-10-14 L2 successor:** [L2 milestones-count decision](LOOM_DECISIONS_2026-10-14.md#interpreter-l2-milestones-count-and-s2-packet-alongside) adds Interpreter L2 as a fourth named accepted-S2 milestone use, after both P-B-refreshed S2a/S2b milestones land with X1's PARTIAL commit. The full S2 packet starts after X1 and runs alongside L2; every other entry gate, official-demo/real-workload-claim/S2-completion bar and native L2/full native `U_N` hold remains. The prior three-use list gains only L2; other FULL defaults remain.

**SOURCE — exact entry-tier question:**

> Some earlier rules say certain work waits until 'S2 is accepted': committing the L1 loop code, starting H1-NL1, and the internal no-loop control. Your two-tier bar lets S2a and S2b each commit as a milestone (tests green, reviews clean, cleanup order checked, non-claims stated), with the full packet saved for real-workload memory-safety claims, the official demo, and calling S2 complete. Should the two S2 milestone commits count as 'accepted S2' for those three gates? Each gate keeps its own reviews either way.

**SOURCE — exact answer:** `Milestones count (Recommended)`.

**SOURCE — selected option description:** "Once the S2a and S2b milestones are committed, L1 can be committed and H1-NL1 and the no-loop control can start, each after its own reviews. Official demos, real-workload safety claims and 'S2 complete' still need the full packet."

| Entry answer binding | Exact value |
|---|---|
| Extraction | `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-10-12-s2-gates-milestones-count.jsonl` |
| Whole-file SHA-256 | `1714d9768ef9f24db279213d18a79ac2b7bd0a426ace4a45c91770a1d58f3187` |
| Question raw-line SHA-256 (line 1) | `d9f0af1160035abeed3201ad531051156de841929858adcacd72fba94745b83b` (3907 B) |
| Answer raw-line SHA-256 (line 2) | `e4006943aa51329b710c3948d3b8818752f3070a5bba7d18a7ee519d76b71e3c` (3893 B) |
| Answer type / role | `user` / `user` |
| Question UUID / answer UUID | `80a3e847-8119-4123-a70c-aa0f497f2fdc` / `c9182f36-4bf5-4a0f-9435-4617b182590c` |
| Answer parent / source tool UUID | `80a3e847-8119-4123-a70c-aa0f497f2fdc` / `80a3e847-8119-4123-a70c-aa0f497f2fdc` |
| Tool-use/result ID | `toolu_01QaLN2K26QaP9bLcGpYbSSA` |
| Session | `05db4389-6c9f-4205-80ce-f7b1bc844d93` |

Raw-line hashes exclude only their terminators. The original two-tier answer above remains exact and unchanged; this separately joined answer settles only the three named entry uses.

An internal no-loop Interpreter result is component evidence with non-claims, not the official demonstration. An earlier proposal's Demo 1 carve-out was not in the question or selected option the owner answered and is **not adopted**. The proposal and its estimated historical defect/timing counts are explanatory input, not new audited evidence or authority. This decision does not declare R8 green, independently reviewed, committed or fully qualified.

**PROPOSED installation order.** Apply the independently reviewed S2-staging/loop-contract install first. This bar's brief preimage is exactly its postimage `ccc03e1c321ecf9e95465b51a2bfe640b01445408a041fc05cd6c45a618f40fd`, not the earlier live brief. Then independently review and apply this three-document patch. Claude B handles the repository commit; Claude A handles the authorized push and external policy pins after checking exact committed bytes. Source reviews, context receipts and new claims remain separate evidence; no receipt is inserted into any hash-bound subject.
