# Loops W1 and Demo 1 order — owner decisions, 2026-10-12

**SOURCE.** At `2026-10-12T23:58:48.600Z` (2026-10-12 18:58:48.600 America/Chicago), the owner selected W1 **"Allow number tuples (Recommended)"** and Demo 1 **"(a) first, then (b) (Recommended)"**. This records the selected private scope and sequencing; it is not implementation or executed evidence.

## W1: nested plain-number projection fields, Interpreter first

For P0 projection, W1 supports fields that are nested tuples of plain numbers, **Interpreter first**. It does not admit arena/loan tuples or widen their remainder/borrow protocol; those remain refused and are decided later with X1. It does not establish that loan-carrying LF-SCAN or the original carried-table comb is admitted as written. Native follows separately; no ordinary-route widening is selected here.

**Exact question:**

> A checking rule only lets a program read a field out of a tuple if the tuple's parts are single numbers or pairs of numbers. It blocks LF-SCAN (the main loop test) and every form of Demo 1's comb finder, whose loop state holds 14 numbers in a nested tuple. Claude G traced it: it is a placeholder chosen as the smallest first version for S1 (the S1 scope paper says deeper tuples are refused 'until separately supported'), and the full store contract says number fields are unrestricted. Allowing nested tuples of plain numbers is one rule change, Interpreter first, and no ordinary program reaches it. Tuples that hold the arena or a borrowed table stay refused for now. What should we do?

**Exact answer:** `Allow number tuples (Recommended)`.

## Demo 1: F-2 first; X1 designed now, coded after L1

The first path uses a fresh task lookup at each read (**F-2**), counted as **"no new storage"** under the owner's first-loop-step rule. X1, the carried-table form, is designed/revised now and coded after L1. This is sequencing and logical-step classification, not a measured absence of physical traffic, a waiver of prepared-bound accounting/cleanup, or acceptance of the open X1 design findings. Current code, exact program/witness/profile, source/account reviews and writer verification still need their own work. Official Demo 1 and real-workload safety/capacity/protection claims remain subject to the full two-tier qualification boundary; this is no official-demo carve-out.

**Exact question:**

> Demo 1's comb finder reads the cost table on every loop step. There are two ways. (a) Look the table up fresh at each read: the loop work (L1) already allows this, and Claude H's rewrite gives the exact expected results in simulation on all 13 test cases. It counts each lookup as 'no new storage' under your rule for first loop steps; it allocates nothing. (b) Hand the table to the loop once and carry it along (X1): this is the form the loop contract describes, but it is new compiler work in six places, and Codex C's review found 4 Medium design issues to fix first. Which order?

**Exact answer:** `(a) first, then (b) (Recommended)`.

## Exact provenance and preserved contract

| Operand | Exact value |
|---|---|
| Extraction | `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-10-12-tuple-limit-w1-demo1-f2-first.jsonl` |
| Whole-file SHA-256 | `909ec815510ebd9acf0d9eb1b4b0c20851983ade4ddaa53828d8ec0a8942b113` |
| Question raw-line SHA-256 (line 1, both questions) | `d7dc033dc782363f5ebfd9ec6d71fc58281a27c5513482ea1f526c3794f92b1e` (7618 B) |
| Answer raw-line SHA-256 (line 2, both answers) | `67aba9b9bcad7fa4489ae1840256241b1ba50e460e20e826f05348f4e6510456` (7353 B) |
| Answer type / role | `user` / `user` |
| Question UUID / answer UUID | `79522238-f284-4e4d-a642-6d94ca55cfbe` / `1424d986-8652-46b4-894c-dc41b79741f7` |
| Parent / source tool UUID | `79522238-f284-4e4d-a642-6d94ca55cfbe` / `79522238-f284-4e4d-a642-6d94ca55cfbe` |
| Tool-use/result ID | `toolu_014TeZeFr2SBsFSGonMKA6MH` |
| Session | `05db4389-6c9f-4205-80ce-f7b1bc844d93` |

Raw-line hashes exclude only their line terminators; the exact question/answer map and parent/tool joins are checked. Explanatory simulation/effort statements inside the quoted question are not newly reconciled native evidence.

Provenance inputs: Claude G G06 HANDOFF `70de6c92e24177cbfcd0f8660e4ef0a1260c85ee93d644088bd1c6513a708125`; Claude E L2 HANDOFF `ad34e1212794c016cbddcefbc8bf44d6c8701221438d457b2116c922a6ff27bb` (§5); Codex C L2 review HANDOFF `d77fe8d3177a3187543bf3faad307b3b47a0956eff55556a09e52b931b07949d` (REVISIONS REQUIRED). Their proposals/reviews supply context; the joined owner answers supply these decisions. The review's design and resource findings are not closed by selecting order.

The installed `docs/compiler/loops/P0_L_CONTRACT_V1.md` stays byte-identical at `dc28474eb3f416757682875ab6176b78aaee1010497f1966033190bf8be5403a`. No code, contract rewrite, profile/limit change, source implementation acceptance, native receipt, writer dispatch or phase completion occurs in this documentary record.
