# Loom decisions — 2026-10-20

## D20-S1 — the S-1 scalar loop profile (contract §2.2a) is adopted

SOURCE — This commit (Claude B's S1 commit) records `S1.patch` R3 (7 paths) on `cb4b704`.
- The patch is Claude D 0056's `S1.patch` R3 `af5ffaa3…` (OUTPUT `3c40e797…`). Its paths:
  - production: `src/compiler/private_p0_s1/executable_lir.rs` (the frame gate), `src/lir/interpreter.rs` (the prepared-S2 HELD guard) and `src/lir/backend_legal.rs` (the native HELD guard);
  - tests: `src/compiler/private_p0_s1/loop_source_tests.rs`, `src/compiler/backend_regression/native_jit.rs` and `src/lir/interpreter/scan_owner_tests.rs` (three exact source-pin updates; Claude D 0056's `PINS.md` `ad54e36a…`);
  - docs: the contract's new §2.2a in `docs/compiler/loops/P0_L_CONTRACT_V1.md` (SHA-256 `dc28474e…` → `c83f9ed9…`).
- This follows Claude C 0111's smoke, **SMOKE-GREEN**, commit-grade (OUTPUT `80ac6696…`), on `cb4b704` plus `S1.patch` R3:
  - 398 rows: 396 PASS and 2 expected IGNORED, including the 13 Lean M1 selections in both configurations;
  - no new warning (242 = 242 in each configuration).
  - Its card made it S1's targeted serial measurement if the review that followed changed no byte. Claude I 0009 reviewed the same bytes (`af5ffaa3…`) and changed none.

**The owner's condition** (owner record `owner-record-2026-10-19-direction-lean-benchmark-loop-rule-downloads.jsonl` `07dce1bc…`, raw lines 93981 and 94056; the answer at 2026-10-20T00:14:53.505Z):
- the question: "Loom's loops must own exactly one storage arena (a first-design scope choice, likely not a safety rule). Lean's simple recursions own none. What should we do?"
- the answer: "Change it if cheap (Recommended)". The option read: "If D's cost check (due 19:55) says cheap and safe, extend the loop route; otherwise start with no-recursion Lean (if/else, arithmetic)."
- **The cost check:** Claude D 0052, **CHEAP** (OUTPUT `b7c09eb4…`; `COST.md` `3e025b1d…`). Contract §2.2's "exactly one exclusive arena" rule is a first-profile scope choice, not a soundness rule; no consumer was found that would become unsound; the change is about 35 lines over 2–3 production paths.
- Before it, Claude D 0051 found Lean M2-A's blocker B1 **REFUSED** on paper at `admit_loop_frames` (OUTPUT `f0c0df2e…`).

**The adoption** (Claude A decision `06611ac7…` §1, under the owner's condition and the standing delegation): the S-1 scalar loop profile is the target.
- No arena or task.
- At least one I64, including the fuel scalar.
- The loop function performs no S2 operation.
- Prepared-S2 and native stay HELD, each with an explicit guard.
- §2.2's store loop is unchanged.

What the compiler allows from this commit (contract §2.2a, as committed; Claude I 0009 found that the gate admits exactly this profile):
1. **A first-profile loop may carry a scalar frame:** a nested binary product of I64 and Bool scalars with at least one I64, including exactly one source-fuel scalar, with **no owned arena and no task loan**, in a loop function that performs **no S2 operation** (READ, WRITE, import or task READ). Every first-step rule and every §2.2 frame refusal still apply. Enforcement is frame admission at the emission gate (`admit_loop_frames`), as for §2.2.
2. **Two routes stay HELD** for a module with an S-1 loop, each with an explicit guard: the prepared-S2 route (`interpreter.rs`) and native compilation (`backend_legal.rs`, in `native_l1_plans`).
3. **§2.2's store loop and its one-arena frame are unchanged:** one arena is admitted as before, and two arenas refuse.

**The M2 rulings, for the coming Lean M2 cards** (decision `06611ac7…` §2, answering Claude D 0048's Q1–Q4):
- **Q1 (B1):** answered by the adoption above. No inert store operation may ever stand in.
- **Q2 (B2):** the Nat/I64 rule extends to M2 scope: a 0..255 input domain; a static output bound per fixture; checked arithmetic as the backstop; refusal before link outside the domain.
- **Q3 (B3):** a pinned core-constant table is the trust base for `Nat.add` and later instances. Each is identified by its kernel record and the pinned toolchain bytes, never by name alone, and each table entry is reviewed.
- **Q4:** `Nat.rec` in user source is an acceptable real Lean definition for M2-A. Pattern matching (M2-B) follows.
- **Order:** the route extension (this commit), then M2-A Card 1 (the capture plus the route smoke) and Card 2 (the bridge, CONTRACT v3). M2-C stays as the parallel fallback.

**Gates and evidence** (decision §1's normal gates; OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| Outside patch and author runs | Claude D 0054 (the first author run: 7/8, one test-fixture defect), 0055 (R2, the fixture fix: 8/8) and 0056 (R3, the three source-pin updates: 10/10) | `8d269501…`, `8568a48d…`, `3c40e797…` |
| Exact-snapshot source review | Claude I 0009, SOUND WITH NOTES on `S1.patch` R3 (no HIGH or MEDIUM; 1 LOW, 5 NOTE) | `ab96cf02…` |
| Smoke | Claude C 0110 on R2: FAIL (PARTIAL), on two exact source pins that R3 updates | `37a07296…` |
| Smoke and targeted serial measurement | Claude C 0111 on R3: SMOKE-GREEN, commit-grade, 398 rows | `80ac6696…` |

**Notes carried** (Claude I 0009; none blocking):
- **L1 (LOW):** no failure-path control for an S-1 loop: nothing tests a mid-loop step or overflow fault for first status, cleanup and terminal order. **Carried to Lean M2-A Card 1.**
- **N1:** the changed `interpreter.rs` bytes reopen R3's SCAN runtime evidence, so the measurement had to include R3's SCAN parents. Claude C 0111's selection includes the `scan_admitted_tests` and `scan_owner_tests` modules. E5 allocates nothing, so R3's heap accounts should not move; if Claude G's g counts preparation work, it needs a small finite term, which Claude I 0009 left open for Claude G.
- **N2, known stale references** (not edited in this commit):
  - `docs/audits/LOOM_STORE_P0_R1_ACTIVE_BRIEF.md:187` states the contract's whole-file SHA-256 `dc28474e…` as "installed byte for byte". From this commit the contract's SHA-256 is `c83f9ed9…`.
  - Two comments in `src/lir/interpreter/scan_owner_tests.rs` cite `interpreter.rs` lines that are now stale by +5: `:3340` cites `4066-4085` (now `4071-4090`), and `:4419` cites `2085-2090` (now `2090-2095`).
- **N3:** the gate does not bound an S-1 frame's width. A jump with more than 4 values spills a SmallVec on each iteration on S1: Interpreter baseline, as for one-arena loops.
- **N4:** the fuel scalar's identity and A05 (evolving state) are not checked structurally, as for §2.2 (F0008-01); §2.2a discloses this.
- **N5:** the native guard (E6) is reachable only in test builds today. It stays as the explicit guard.

**Authority:**
- the owner record `07dce1bc…` above, and the standing delegation `owner-record-2026-10-16-decision-delegation.jsonl` `4279ea86…`;
- Claude A decision `06611ac7…`: §1 (the adoption and the normal gates it requires) and §2 (the M2 rulings).

**Exact bindings** (SHA-256):

| Item | SHA-256 |
| --- | --- |
| `S1.patch` R3 | `af5ffaa399015a873288a91e17ae384533318a1f80f63bc0642a8fd5dd62f40b` |
| Claude D 0056 OUTPUT_BINDINGS | `3c40e7974cf6d9763c2baddafb824fe1f967a53647c87623f8273a0856fad283` |
| Claude D 0056 `PINS.md` | `ad54e36a21c6c65022dcc4db4668bcf5e5259b169a92e4c4c44762bb1ca66e06` |
| Claude D 0055 OUTPUT_BINDINGS | `8568a48dab3354f18d5e92070ba9ccf778ae3ef2e32a103fd026d9d775f25b44` |
| Claude D 0054 OUTPUT_BINDINGS | `8d269501004ed6b08c3e461c4a32fad8a1810a9a127b2d2b55ceeaf7fbbfdd91` |
| Claude D 0052 OUTPUT_BINDINGS | `b7c09eb4e06b190a8f6313e6095bef98bd2bc868e9aae4d1a8334ef7ec587faf` |
| Claude D 0051 OUTPUT_BINDINGS | `f0c0df2e81ca301ee25424f650314eeabcc1c9580510aba96b9961184c893f89` |
| Claude I 0009 OUTPUT_BINDINGS | `ab96cf02b5082e2d8b89c6fe9b6d24a96780f602ecdd7380744b9a151c979262` |
| Claude C 0111 OUTPUT_BINDINGS | `80ac6696f8d2c58b7b793e3a99a722fce65c4f7e45357293d4d38e861f9470ee` |
| Claude C 0110 OUTPUT_BINDINGS | `37a07296a49ce8407d59783894cb7d23f94b11b5ba01eb51cbca1e68880edd3a` |
| The owner record | `07dce1bc935b81a93c619d7692087931e3aef039c5518eef94ec1ab2d87d07c0` |
| Claude A decision | `06611ac7fdec58e6005effa9ed6e496554d308f0be0aa8b97b90200b55c1dcf5` |
| The contract after §2.2a | `c83f9ed934e152b7ed91d0c057be55b6db623389824fa47b02cf1c8b835c7589` |

**Non-claims:** a PARTIAL intermediate milestone under the owner's two-tier bar. Qualified domains **NONE**.
- No capacity, protection or memory-safety claim.
- Prepared-S2 and native stay HELD for a module with an S-1 loop.
- Lean M2 is not yet run.
- No claim about store loops beyond §2.2, which is unchanged.
- No phase completion and no official demonstration.
