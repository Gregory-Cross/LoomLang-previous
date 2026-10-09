# Store P0 owner decisions — 2026-10-09

**SOURCE — verified owner selections, recorded by the repository writer under card 0086.** Under [PD-7](LOOM_PORTFOLIO_DIRECTION_DECISIONS_2026-10-09.md#pd-7-the-bounded-store-comes-first) (the bounded store comes first), the owner decided the three adoption rows of Codex A's reviewed store P0 packet. P0-SEM is adopted. P0-PROFILE is adopted: the small probe comes first. P0-LIMIT is adopted with one owner amendment: lab and probe runs give the reference interpreter a per-run budget of 1,000,000,000 steps, while its default for everything else stays 1,000,000 steps and 1,024 call depth. This record adopts store semantics and a probe profile on paper. It changes no code, compiler limit, pinned contract or phase, and every proposed control and measurement stays **NOT RUN**.

## Authority and exact words

**SOURCE.** Every record is in session `05db4389-6c9f-4205-80ce-f7b1bc844d93`, original log `C:\Users\grego\.claude\projects\c--Users-grego-Loom-release-repair\05db4389-6c9f-4205-80ce-f7b1bc844d93.jsonl`. Two extractions in `C:\Users\grego\.codex\reviews\_relay\inputs\` carry them; each row equals its original physical line byte for byte. Times are UTC, with CDT (UTC−5) in brackets. Only the owner's answer lines bind. The other rows are context: the owner's question about what the three decisions are (which also carries operational notes about Claude sessions), an assistant tool call, and the two questions.

| Extraction and SHA-256 | Original line | Role / association | Raw-line SHA-256, excluding only the line terminator |
| --- | --- | --- | --- |
| `owner-record-2026-10-09-store-p0-decisions-claude-c-off.jsonl`, `47414fa361cd37791e8dbd006f8ceac46e8c457ce28e43b87fd99ec7be4d4b61`, row 1 | 57403 | Context: owner message; UUID `d1a6ccca-c02b-4ce8-8451-382e9377dad5`; `2026-10-09T21:47:22.714Z` | `fe84bf5d94cbb5f92884e50015ab5bb2ccb9de45a27bc80555a132bb8544ce4a` |
| Not in the extraction; verified in the original log | 57413 | The three-question group; assistant UUID `abc8d1aa-cd93-48ab-8d04-96a401e79bd3`; tool `toolu_019DBjxV8jTXJo1a9xa1jmc9`; `2026-10-09T21:47:57.991Z` | `aae9af26d2fa73c19eeea176791d8a19b46688b0f08924ed9f1a7f2df9ca5e1f` |
| The same extraction, row 2 | 57414 | **Owner answer**; UUID `45b75112-efbb-4add-a8e9-f5de95517530`; parent/source assistant and tool-result ID match line 57413; `2026-10-09T21:50:44.326Z` (16:50 CDT) | `04eb65787a4a096bd869f3f467c8bd424eb4086a415d74c90b82a37105051180` |
| The same extraction, row 3 | 57435 | Context: assistant tool call; UUID `07172733-4847-4006-a67c-cebdc852e92e` | `15fcb0335314e2442f47da7c4d8ffdb8008a2a7b7c1df00e698e91f1bf5ace4b` |
| `owner-record-2026-10-09-p0-limit-step-budget.jsonl`, `f756954629c2e1ca944b069fd1ce9f9b8665fc7139fa805589278d73a26e6c94`, row 1 | 57722 | P0-LIMIT question after the census; assistant UUID `41af968b-5547-4a6a-8e72-8e3e919aa87d`; tool `toolu_01VAaEmnpdvqhEzqMJa5r6xD`; `2026-10-09T23:20:54.566Z` | `682b773f76adbe688488b6f29aacc26a18611a56b0a09e80956017b49e293d37` |
| The same extraction, row 2 | 57723 | **Owner answer**; UUID `112fee62-57bf-4f9b-ad3a-d4b901f92967`; parent/source assistant and tool-result ID match line 57722; `2026-10-09T23:36:19.901Z` (18:36 CDT) | `88b52ac660fef1c945e8161bc735c0a138d7100f6c1c4b0a484176857a965ae4` |
| The same extraction, row 3 | 57727 | Step-budget question; assistant UUID `f3f78a12-13c3-4570-949c-704d1a9825cc`; tool `toolu_01BjVX3on4wMPz3e7bEXsFif`; `2026-10-09T23:36:39.169Z` | `fe4f0b8987480042a916e01872a66e7846740db1dbb769c79d96a8d687bcbf0c` |
| The same extraction, row 4 | 57732 | **Owner answer**; UUID `6680e20a-9f7c-42b5-8ace-17a577d231fb`; parent/source assistant and tool-result ID match line 57727; `2026-10-09T23:36:47.679Z` (18:36 CDT) | `94bcf33449b8305d507b66a0a6d6647b7a86cc2468aacd60f8ecc4c3101859cc` |

**SOURCE — the three answers at line 57414.** No annotations or notes were attached.

| Decision | Exact question | Exact answer | Selected description |
| --- | --- | --- | --- |
| P0-SEM | “P0-SEM: What should the lab's first storage be? Proposed: one fixed-length integer buffer that's always fully filled in (no garbage values), split into read-only problem data (e.g. the city-distance table) plus one working area that only one owner can change. Reads and writes are checked against the bounds, cleanup is explicit, and problems give a clear refusal instead of a made-up value.” | “Adopt it (Recommended)” | “Adopt this narrow store design. It's the smallest thing that can hold a 1,000-city cost table and a working tour. All four reviews closed with no findings.” |
| P0-LIMIT | “P0-LIMIT: Should the compiler's current resource limits stay as they are, with the store's real memory layout, setup and cleanup costs required to fit inside them before anything runs? (The alternative is raising limits, which would need its own review.)” | “DId we already test how far we can raise the limits or are these just assumed?” | None: the owner answered with a question |
| P0-PROFILE | “P0-PROFILE: Before building the whole lab, should we first prove one small, unchanged Loom program (a row scan plus a state update) works and is economical at sizes from 3 up to 1,000 cities, with safe arithmetic, storage and stopping bounds set before each run? Bigger workloads would come later, after review.” | “Small probe first (Recommended)” | “Run the small same-source probe up to 1,000 cities first. It catches problems like hidden copying early. Then expand, with review.” |

**SOURCE — P0-LIMIT after the limit census.** Codex B's limit-provenance census (B131) answered the owner's question. It found that “limits were actually raised and studied before”, that many other exact numbers “remain expressly selected provisional policy, not derived safety bounds”, and that “P0 headroom is NOT MEASURED”. The owner then answered twice:

| Lines | Exact question | Exact answer | Selected description |
| --- | --- | --- | --- |
| 57722 / 57723 | “P0-LIMIT: P0 adds no new limit and keeps the existing ones. The probe measures real use at all five sizes. If a limit actually gets hit (most likely the interpreter's 1,000,000-step default at 1,000 cities), raising it comes back to you with the measured number. Adopt that?” | “Raise the step budget now” | “Raise the interpreter's 1,000,000-step default for the lab before the probe, so N=1,000 can't stop on it. That needs a number picked now, without measurement.” |
| 57727 / 57732 | “How much should the step budget be for lab runs? At 1,000 cities the lab loads 499,500 distances. A generous estimate of 100 interpreter steps per distance gives about 50 million steps. The only cost of a higher budget is that a stuck program runs longer before it's stopped (rough guess: seconds to a few minutes).” | “1 billion, lab runs only (Recommended)” | “About 20× the generous estimate. Set per run for the lab and probe; the 1,000,000 default for everything else stays the same.” |

The unselected options were “Adopt; probe measures (Recommended)” and “Audit placeholders first” at 57722, and “100 million, lab runs only” and “1 billion as the new default” at 57727.

## The reviewed subject

**SOURCE.** The rows come from Codex A's packet `C:\Users\grego\.codex\reviews\2026-10-09-CODEX-A-STORE-P0-CONTRACT-R2`: HANDOFF `fb83fb92b94dc7b46506da3dec809aec1b59d59a0f04265b5bcad145bbbccdbb`, OUTPUT `ee5402729c5b8a969d82dff868d7ae266e794896af2259f3753c92988e4fe473`. Its `DECISIONS.md` is `3c0f7c2869303240ade862cbb87c1cd773f944fe5aac9d9574475e2e1b85a14b`, `CONTRACT.md` is `9c4a1d04853f8fa6a0a5538b87292b14a96d3648d608f57074514c5d1d0e11e2` and `PROBE.md` is `9133fc6ab9227df2e1b806ef7deadc5090739f70c50c3f67e420e0eafb37adab`. Each of the four reviews was sealed before the 57414 answer:

| Review | Verdict | HANDOFF SHA-256 | OUTPUT SHA-256 |
| --- | --- | --- | --- |
| C154, R0 source and semantics | CLOSED, no finding | `862db0f4edd4098956ba37154c6e0d688abb104bfa9fa1b158b8a3cee7074221` | `384f91d8b59068daa09e6d78d3fbcec186bc975e43b8b5c1dda1064fbe8ce2f3` |
| B126, R2 account delta | CLOSED, no finding | `63ec0e3f5c095608923b6684f0be0de6c0f5bf8186a4463acd8ca8aa69f06ef0` | `a10b22cb5f29e849c2ead553ddf7db6dd1b52e196a0ead35c6a8bfaee4e9ce6d` |
| D117, R2 target conformance | One routing finding, D117-R1: the packet lacked Codex C's focused R1/R2 delta disposition. Otherwise “no additional target conflict” | `2911e41203fc5a22a31b68f62a21544595e792cce7a02de8c8fe0ae545cff434` | `d5c5dc4065c941a309bb28d381611330726497e691cdf1decfe96a9a996e3830` |
| C161, R0-to-R2 semantic delta | CLOSED, no finding; it supplies D117-R1's missing disposition | `d0ed906adb33d160ae80f85c65c15e52a1b1ef29ee159dabbb27d8543fc18605` | `cb0f13df9e5dc557cff877698e06380cf437c2be55662070767757a806e9c76f` |
| B131, limit-provenance census | Delivered; sealed between the two P0-LIMIT answers | `e133cd54911d2267c055bde02b80cec69b6800cd964269d79baf45c5a07b148a` | `4a761eaa810f0d1ccbebc40503b91a7f8e635d4dd85e8b10fc0a5357c74c7b9b` |

## P0-SEM. The store's meaning is adopted

**SOURCE — the adopted recommendation, verbatim from `DECISIONS.md`:**

> **Adopt the narrow CONTRACT §§1–7:** nonescaping read loans; exclusive successor ownership; complete initialization; status-partial constructor/access failure with no invented recovery value; source-defined incomplete/suspended results for normal worker limits; in-place physical updates without payload cloning; no resizing/raw pointers/shared mutation. Require exact source resolution, versioned schemas, lawful captures and full loop results before relying on them.

**SOURCE — what changes.** The lab's first store is the one initialized I64 buffer family that the row's plain wording names: fixed length, read-only input, one owner for writable state, checked reads and writes, and explicit cleanup. Its meaning is `CONTRACT.md` §§1–7 at the hash above.

## P0-PROFILE. The small probe comes first

**SOURCE — the adopted recommendation, verbatim from `DECISIONS.md`:**

> **Adopt the derived provisional profile below and PROBE protocol**, initially on the disclosed experimental route. All normal source/phase rejections remain visible. Price the actual generated source and required continuation before execution. Larger candidate/cut/frontier/potential profiles are separate measured expansions, not implied by this probe.

**SOURCE — what changes.** The first program qualified is the one fixed source of `PROBE.md`, at 3 to 1,000 cities on the measurement ladder 3, 8, 64, 256 and 1,000. Its profile is the packet's "Recommended D11 envelope". In the row's own words, it constrains “this experimental workload, **not Foundation's required population, its accepted thresholds, the target core Int carrier or PD-6's broader development permission.**”

## P0-LIMIT. Existing limits stay; lab runs get a 1,000,000,000-step budget

**SOURCE — the row's recommendation, verbatim from `DECISIONS.md`:**

> **Keep all existing compiler limits unchanged by P0.** Use checked nonnegative length and target addressability; an admitted allocation is `8L + exact layout/metadata`, initialization and discharge allowance preauthorized. No new language-wide 1,000 or 65,536 limit. The workload's smaller limits belong to P0-PROFILE. Freeze concrete descriptor/root/image/ticket/retirement/handle/issuer/scratch widths, prospective populations, terminal reserves and refusal operands after S1/S2/H1 design review before any complete fit claim or launch.

**SOURCE — the owner's amendment.**
- Lab and probe runs set the reference interpreter's `max_steps` to 1,000,000,000 per run.
- The default in `src/lir/interpreter.rs` stays unchanged for everything else. At HEAD that is `max_steps: 1_000_000` and `max_call_depth: 1_024`.
- The budget was picked without measurement, as the selected option says.

**INFERENCE — the reading.** The 57722 question framed P0-LIMIT as “P0 adds no new limit and keeps the existing ones”. The owner's choice changes only when, and by how much, the lab's step budget is raised. So the row is adopted with this one amendment. It changes no compiler limit and no interpreter default. Any other limit raise comes back to the owner with measured numbers: 57722 framed it that way, and the row's amendment column says “Any later compiler-limit change requires its own derived account and owner decision”.

## What these decisions do not change

- **The rows' follow-up work is not done here.** The “What adoption would amend” column lists it: a new, separately identified source/access/operation contract; a target-spec successor or addendum for the `Vector<Int>`-compatible access profile and operations; versioned signature/CM/EA/UL and representation/host contracts where consumed; the new workload/admission/measurement-profile document and operation-schema bindings; the new runtime allocation/work/cleanup profile and resource account; and updates to the store sequence, roadmap and I3-E source-support ledger. Each is follow-up work with its own review.
- **No pinned base contract is edited.** This record does not claim that public `Vector` is implemented.
- **No compiler limit changes,** and the interpreter's default limits stay as they are.
- **No public demo on the experimental route is authorized.** PD-6 still requires a later owner decision for one.
- **The probe's numerical capacities and widths stay HELD** for the H1/profile review, as `DECISIONS.md` and its review keep them.
- **All proposed controls and measurements stay NOT RUN.** That includes the probe's five sizes and its checkpoint controls.

## Pointers and index

**SOURCE — edits in this change.** One insertion-only pointer, after [PD-7](LOOM_PORTFOLIO_DIRECTION_DECISIONS_2026-10-09.md#pd-7-the-bounded-store-comes-first) in the portfolio record. No index entry is added: the [roadmaps README](README.md) lists no dated decision records.

## Verification boundary

| Proposed control / action | Status |
| --- | --- |
| Independent faithfulness review of this record and its pointer | NOT RUN |
| Store source contract, target-spec addendum, versioned contracts and profile document | NOT RUN |
| S1/F1/H1 implementation and the H1/profile review of capacities and widths | NOT RUN |
| The probe at 3, 8, 64, 256 and 1,000 cities, with the 1,000,000,000-step lab budget set per run | NOT RUN |
| Any compiler-limit change, public demo, cutover or phase advance | NOT RUN |

The writer's SR-PY and GATE-SRX-1 R1 checks for this commit are recorded in its card-0086 handoff, not here. The owner records supply the selected authority. Coordination state, routing cards, filenames and assistant-written question framing do not, beyond the exact options the owner selected.
