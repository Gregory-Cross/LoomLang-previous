# Owner decisions — 2026-10-13

SOURCE owner decisions. This record supplies no implementation result, review acceptance or phase advancement. Exact owner answers control; assistant context and estimates supply no measured evidence or numerical budget.

## U03 test-only permit

SOURCE owner answer: **“b”**. Its pinned extraction contains only that user answer. Separately verified assistant question/options **CONTEXT**, not an owner quotation:

> **Needs you, when convenient:** what to do about those 346 tests.
> - **(a)** Measure the 27 internal sizes properly and lift the stop for real. That's several agent-days, and worth it only if that part of the compiler comes back into focus soon.
> - **(b) Recommended:** let tests, never production code, run past the stop, with a clearly labelled test permit. That's about a day plus reviews. It brings back roughly 330 tests that have been dark for four days, and the production route keeps refusing.

SOURCE decision / INFERENCE scope: tests alone may pass the U03 stop with a clearly labelled test permit; production continues to refuse. This does not lift the production stop, accept the 27-size account or adopt the contextual estimates. The context is the answer's conversation parent, not the physically previous JSONL row.

## Native L1 and W2 + X1

SOURCE bound question:

> Native loops: the loop contract you installed says compiled (native) loops wait until both loop stages (L1, done tonight, and L2, not started) are accepted on the Interpreter, plus a separate acceptance of the native memory bound. Should we make an exception, like 'start L1 now', and start native code for the first loop stage (L1) now as reviewed drafts? That is the path to the comb finder running as machine code instead of on the slow Interpreter.

SOURCE exact answer: **“Start native L1 now (Recommended)”**.

SOURCE decision / INFERENCE scope: native L1 reviewed drafts and the native side of the tuple fix may start, as an exception to the installed loop contract's native order. Usual reviews, Claude B measurements and the milestone bar still gate commit. **Native L2 and full native U_N stay held.**

SOURCE bound question:

> L2 and the carried table (X1): the loop contract's own examples carry a borrowed table inside the loop state, which needs tuples that hold the arena or a borrowed table (W2). You allowed only number tuples so far (W1), and said to decide W2 together with X1. Should we start designing and building W2 + X1 now?

SOURCE exact answer: **“Start W2 + X1 (Recommended)”**.

SOURCE decision / INFERENCE scope: design and build W2 + X1 together, with design review before code and the soundness and memory reviews. This permits starting the work toward Interpreter L2; it does not declare L2 accepted or lift native L2/U_N holds.

## T1-4b: narrow borrowed-table take

SOURCE bound question:

> In two of the loop contract's examples (LF-SCAN and LF-FIND), the loop state starts with a pair: the borrowed lookup table plus the arena (the program's working memory). When the loop ends, the program takes the arena out to hand it back, which means pulling the whole pair out first. Our safety rule for the borrowed table currently allows it only in operations that look at things, never in a 'take', so it refuses that step even though only the arena moves. The comb finder isn't affected either way.

SOURCE exact answer: **“Allow it, narrowly (Recommended)”**.

SOURCE decision / INFERENCE scope: the borrowed task table may accompany a take when **only the arena is taken**; it emerges as the **same borrow, still confined to the loop**. All three checks enforce this, with inside-loop, outside-loop and forged-case tests. **LF-SCAN and LF-FIND stay as written.** This supplies no general borrowed-table take/export/escape permission.

## No demo target

SOURCE exact owner text, in timestamp order:

> I kinda want to skip demo 1 and just work towards a more impressive Demo, do you think Demo 1 will impress anyone?

> actually I think we should decide later

> I think I don't want to do any of those demo's I want to wait until we can do something more impressive

SOURCE decision / INFERENCE scope: **no demo target; capability first**. The Demo 1/Demo 2 target clauses are superseded as targets; choosing a future demo is deferred. No replacement audience, workload, date or official-demo qualification is selected. Existing development review/milestone and full official-demo/real-workload/stage-completion gates remain.

## Superseded history only

SOURCE historical bound question:

> Which demo should replace Demo 1 as the first real target? Codex D's paper recommends the technical audience first. One caution in its own words: Loom doesn't yet prove a general memory bound for any program, so the claim would cover this one program and its declared family of inputs. That is still unusual and checkable.

SOURCE historical exact answer: **“Technical audience (Recommended)” — SUPERSEDED; not adopted as an operative target.** The selected answer at `2026-10-13T01:49:06.700Z` was reversed by “actually I think we should decide later” at `2026-10-13T01:51:02.671Z`, then followed by the later no-demo text. Preserve the `2026-10-12` filename; timestamps are quoted in UTC. Codex D0171's options paper is historical input, not a current target or accepted capability.

## Exact bindings

SOURCE extraction files under `C:\Users\grego\.codex\reviews\_relay\inputs`; original session `05db4389-6c9f-4205-80ce-f7b1bc844d93` under `C:\Users\grego\.claude\projects\c--Users-grego-Loom-release-repair`. Raw-line hashes below exclude only terminal LF. Question/tool/answer joins were verified; U03 question is separately bound context. Full physical-line/offset/UUID/role/tool receipts are in `C:\Users\grego\.codex\reviews\2026-10-13-CODEX-D-DECISION-RECORDS-R1\OWNER_BINDING.json`.

| Extraction | Whole-file SHA-256 |
|---|---|
| `owner-record-2026-10-13-u03-test-only-permit.jsonl` | `d2e2c6a24629ea39f494169e7a4223a5c83352f5e685fe2741b1aeb7b2abf26e` |
| `owner-record-2026-10-13-native-l1-and-w2-x1-start.jsonl` | `a58eebc37f304ee788e1e7cf7b9c436344319662fa5d067d668b053b9b98187f` |
| `owner-record-2026-10-13-oq1-t1-narrow-take.jsonl` | `11d34f0c42ed049b41cd4e910290308de93987a2a1109aa3e2fe7cbbabe05392` |
| `owner-record-2026-10-13-no-demo-target.jsonl` | `e0293fedef35bbba2fb5b075d53fc1b33b30f0b160c5b2598b0d2cd7b7828a5b` |
| `owner-record-2026-10-12-demo-target-technical-audience.jsonl` | `98a4bb460bfca6bcf4039a31947fd58c50efc86aec6c5f96622b606fad2141a0` |

| Extraction row | Type | Original physical line | Raw-line SHA-256 |
|---|---|---:|---|
| u03/1 | user | 73026 | `1170b5b962d96369f34bca0aefa745fb7834b3205208f76c799f31f7536d1d5c` |
| start/1 | assistant | 72891 | `21fbc4c259d4f226e067e944d25e10709691397d74d83452e57a5d30315af89d` |
| start/2 | user | 72892 | `aeca3ea8b391a7a067810c5bc895cb0ba00975bd621206ad9ff368ff6639d9a2` |
| take/1 | assistant | 73100 | `74c38235f67c5ebc7cabe10949be5f40b9dd7f5ff05e898211d787738ef75ee8` |
| take/2 | user | 73101 | `6d6d620c3c6112fcc837792c060a4f7903788400dd2f0bae91186d164e62935b` |
| no_demo/1 | user | 71495 | `2c408dccf07b442111ffa8d2ff7dbe4b046e73a0a7b2a83e6d54abd331f0f270` |
| no_demo/2 | user | 71765 | `10da1dfd4eefeac820d6d73671d7bbd881ce31eee855a93ad1460dd974ba9ed2` |
| no_demo/3 | user | 72846 | `e0a83410f8301905222a8b6d4311d8e5f9e9d4f50914c5c7621e5259815174fe` |
| history/1 | assistant | 71737 | `2299485a8a3193ca1ba9812add0306ef3b409920ea81dc8d87968c91098d7cd1` |
| history/2 | user | 71738 | `5a316d61123639f975d86e7a3d4c1a100af4ebbe0d332882b93e6d0b4a7a7471` |
| U03 parent context | assistant, context only | 73023 | `9c473dc76045174017323e93db9ea91bb812833ea4127c5b303898cb88d9fd1d` |

SOURCE scope: this records only the verified decisions above; it supplies no implementation, account qualification, milestone completion, automatic next-phase permission or new demo target. Actual implementation and qualification results require separate evidence.

## Q1: distinct borrowed-table representation (P-B)

SOURCE exact owner answer: **“Own kind of value (Recommended)”**, at `2026-10-13T22:47:08.170Z`.

SOURCE decision / INFERENCE scope: borrowed task tables have a distinct representation. This changes S2a's committed `Import` representation and S2b native's acceptance of it. No loop-parameter representation exception is added to preserve the former S2 representation. The separate loop-helper admission and existing scope rules still apply.

SOURCE proposed design mapping: X1 + W2 R4 §3.2 gives every task loan its own P0 entry of class `BorrowableReference`, distinct from the `Managed` owned-arena entry. This records Q1's choice; it does not accept the design or implementation.

SOURCE decision / INFERENCE evidence boundary: **retain the S2a/S2b milestones**, but obtain fresh S2a/S2b source and account reviews, rerun their required tests and re-measure the changed representation on exact integrated bytes. **Old passes, reviews and measurements do not transfer.** Proposed reruns and re-measurement are **NOT RUN** by this record. Existing milestone/full-qualification, native L2/full `U_N` and official-demo holds remain.

SOURCE bindings: `owner-record-2026-10-13-q1-p-b-representation.jsonl` in the extraction root above has whole-file SHA-256 `a72998ef582c711a5e940f938701a25454e384f13525de4a8b09c482af73ea1b`. In the same original session `05db4389-6c9f-4205-80ce-f7b1bc844d93`, question line **73327** has raw SHA-256 `b1b1214afebacf05b2ec386879cee673d8715366bd29337a5a597d5bc9b30ea7`; answer line **73332** has raw SHA-256 `37a231c3cc300f5bdda6f8db25e4d65cfbfa6dbe7eb5957add21eecb4e17b0a7`. Raw hashes exclude terminal LF only. The complete role/parent/question/answer/tool joins are bound in `C:\Users\grego\.codex\reviews\2026-10-13-CODEX-D-Q1-DECISION-RECORD\OWNER_BINDINGS.json`; design R4 §3.2 is bound at SHA-256 `7998834556c4e4b068f1da9ccf5fd004b0e8ec4903a8f15b65f7e224becf3841`.

## Second measurer and author compile checks

SOURCE exact owner answer at `2026-10-14T03:02:02.572Z` (2026-10-13 in America/Chicago):

> Authors compile-check (Recommended), yeah use claude C as the second measurer or whichever one is on Opus xhigh, isnt D on SOnnet?

SOURCE decision / INFERENCE scope: Claude C, or another assigned Claude agent on Opus xhigh, may also run **no-commit measurements on isolated scratch copies outside the repository**, taking turns with Claude B for the one build slot. Claude B remains the sole repository writer and committer. This records the selected measuring role; the answer's question about Claude D's model is not a model-change instruction or proof of anyone's active model.

SOURCE decision / INFERENCE scope: assigned Codex authors may run an **offline compile check on their own isolated scratch copy before sealing an outside patch**. It is a check only, not an independent review, runtime measurement, qualification or permission to commit. The bound option calls for trying one agent first; the coordinator's card assigns that initial trial to **Codex E 0015**. That trial assignment is operational context, not added owner quotation. Trial/build/compile results are **NOT RUN** by this record.

SOURCE retained boundaries: every native build or compile check holds the shared slot through `C:\Users\grego\mods\loom-build-slot\slot.py`, released when it ends, including failure. Serial test-suite execution retains its existing rules; the build slot covers compilation, not the whole measurement run. Exact source/configuration receipts and subject-isolated outputs follow `docs/tooling/LOOM_MUTATION_BUILD_ISOLATION.md`. Existing sandbox limits, Cargo.lock/toolchain, independent peer reviews, author/non-author separation, writer/commit-time gates and milestone/full-qualification/phase holds remain. No lane profile is commissioned and no control or memory/account result is supplied.

SOURCE bindings: extraction `owner-record-2026-10-13-second-measurer-author-compile-check.jsonl` has whole SHA-256 `ac085a286c42a5648d744957b583642e745bae1596d1b8ddf28cf52dc801edf8`. Original session `05db4389-6c9f-4205-80ce-f7b1bc844d93`: question line **74432**, raw SHA-256 `df64051c0359d2c4c2f82f566114bce837ab0fbe56253a51db5ed8782c14c3b4`; answer line **74437**, raw SHA-256 `b9dc8077bd97ca0eba61c62c0f5c70675ef952616a592cac4f1529e2b2340cb6`. Raw hashes exclude terminal LF only. Exact original-row/role/tool/parent/question/answer receipts, plus the earlier bottleneck attachment as context, are in `C:\Users\grego\.codex\reviews\2026-10-13-CODEX-D-AGENTS-MEASURER-COMPILE-CHECK\OWNER_BINDING.json`.

## Private L1 exits now, then Interpreter L2

SOURCE exact owner answer at `2026-10-14T03:41:31.505Z` (2026-10-13 in America/Chicago):

> Exits now, then L2 (Recommended)

SOURCE decision / INFERENCE scope from the selected option: **start now by finishing private L1 exits**, so every admitted way out returns the full declared result and the right memory area. **Then start Interpreter L2 product loops once X1 and the S2 re-measurement land**: repeated read/compute/write steps over a table and one memory area. This chooses the development sequence, not an implementation or acceptance result.

SOURCE retained boundaries: **L2 keeps its own entry gate.** The accepted-S2 milestone exception remains confined to its three named uses; it is not extended to L2. Existing source, no-loop, profile, backedge, generated-helper, custody, resource/account, independent-review and writer gates remain. **Native L2 and full native `U_N` stay held.** This record grants no capacity/protection claim, official-demo target, stage completion or phase advancement. All proposed implementation, build, test and re-measurement controls are **NOT RUN** by this record.

SOURCE bindings: extraction `owner-record-2026-10-13-exits-now-then-l2.jsonl` has whole-file SHA-256 `58207056ac0e46aa8a9ebbc5e6b82af0cd603f6ff698b74c5520f0cf5058c251`. Original session `05db4389-6c9f-4205-80ce-f7b1bc844d93`: question line **74663**, raw SHA-256 `3bd25aca7145ca70b65fe7ff733e31a1bda265fd259c7fe6f8cf2c5c59b917d4`; answer line **74664**, raw SHA-256 `f40988115c1e4db78b23a73edb09c051332257e103758a2d2e51e30cc7a0d7b7`. Raw hashes exclude terminal LF only. Exact original-row/role/session/parent/tool/question/options/answer joins are in `C:\Users\grego\.codex\reviews\2026-10-13-CODEX-D-EXITS-L2-DECISION-RECORD\OWNER_BINDING.json`. Codex G's `OPTIONS.md`, SHA-256 `460f6e84d3a64fb43489ac0ea3c018f29d32f152927d149e6c5869975d047df3`, is proposal background; its round estimates are not owner-selected budgets, measured results or authority for other options.
