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

## D20-M2 — the Lean M2-A and M2-B bridges: real Lean recursion runs as S-1 loops

SOURCE — This commit (Claude B's M2 commit) records two stacked outside patches on `66f3607`, both by Codex F:
- **M2-A** (CONTRACT v3): `M2_BRIDGE.patch` R0 `1ee8230b…` (OUTPUT `fc2c7598…`), 26 paths:
  - the translator `tools/lean_transpiler/src/m2.rs`, mounted in `tools/lean_transpiler/src/lib.rs`;
  - the test-only bridge tests `src/compiler/private_p0_s1/tests/lean_m2_bridge.rs`, mounted in `src/compiler/private_p0_s1/tests.rs`;
  - 22 byte-exact Lean 4.34.0 capture fixtures under `tools/lean_transpiler/tests/fixtures/m2/`.
- **M2-B** (CONTRACT v4), stacked on M2-A: `M2B_BRIDGE.patch` R0 `ce08fbbc…` (OUTPUT `536e5477…`), 30 paths:
  - the translator `tools/lean_transpiler/src/m2b.rs`;
  - crate visibility for `m2.rs`'s target parser, with rustfmt wrapping (no M2-A admission, emission or checker decision changes);
  - the test-only bridge tests `src/compiler/private_p0_s1/tests/lean_m2b_bridge.rs`;
  - 25 byte-exact capture fixtures.
- No production compiler path changes. M1's bytes and every S-1 production path are unchanged.

**What the Lean bridge translates from this commit** (each by kernel record, never by name; each refusal comes before link):
1. **M2-A:** `Nat.rec.{1}` iteration with a constant motive `fun _ : Nat => Nat`, the zero minor `Nat.zero`, and a step `Nat.succ^k acc` (k ≤ 3), `Nat.add acc i`
   or `Nat.add i acc`, applied to the root binder. Fixtures: `triple` and `sumBelow`, on inputs 0..255 (static bounds 765 and 32,385).
2. **M2-B:** pattern-matching structural recursion as Lean 4.34.0 compiles it. That is a `Nat.brecOn.{1}` root with a constant motive, its `_f`, and a two-case
   zero/succ `Nat.casesOn` matcher, identified by record (`sumTo` reuses `fact.match_1`). Only `n` and the first projection `x.1` may appear in the successor case. Literals
   are `OfNat`; arithmetic goes through the pinned `HAdd`/`HMul` chains. Fixtures: `fact` on 0..20 (at most 20!) and `sumTo` on 0..255 (at most 32,640).
3. **Both emit the S-1 countdown loop** of contract §2.2a, with no store operation. An independent checker parses the emitted text and re-derives every mapping in the
   receipt (v3 and v4).
4. **The trust base is the pinned core-constant table** (D20-S1's Q3). M2-A pins `Nat.add`. M2-B pins 41 records for `fact` and 30 for `sumTo`, with `Nat.add` and
   `Nat.mul` mapped to checked `add` and `mul`, never translated through their logical models. The table is a trust-base choice, not Lean kernel rechecking.
5. **The Nat/I64 rule** (D20-S1's Q2): the input domains above, static output bounds, refusal before link outside them, and checked arithmetic as the backstop. M2-B's
   second guard runs `fact` at 21 past the domain gate: its first status is `Integer overflow`, never a wrapped value, followed by a clean cleanup and terminal order.
6. **The source gate:** M2-A's fresh-source template admits only its exact captured module or an exact standalone selected definition; M2-B's admits only its complete exact captured module. So today
   the bridges translate exactly these four definitions. A new Lean source needs a new reviewed capture and template; the grammars bound how far one may reach.

**The evidence** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| Scoping | Claude D 0048 | `331028e6…` |
| Card 1 (capture, decode, route smoke) | Claude D 0057, M2-A GO; Claude D 0058, M2-B GO (M2-C NO-GO, below) | `e5d898ab…`, `8cc5ace4…` |
| Outside patches and author runs | Codex F 0123 (9/9) and 0124 (23/23) | `fc2c7598…`, `536e5477…` |
| Exact-snapshot source reviews | Codex C 0302 and 0303, both SOUND | `409dc458…`, `48e5c53f…` |
| Independent replays | Claude C 0112 (M2-A) and 0113 (the stacked M2-A + M2-B image, this commit's measurement), both MEASURED-GREEN | `230cae96…`, `7faa9cb6…` |

- Each authentic sweep matches **both** Lean's `#eval` and `#reduce`: `triple` and `sumBelow` 256/256 each, `fact` 21/21 and `sumTo` 256/256. `#reduce` prints
  `Nat.zero` at 0, which is read visibly as 0.
- Claude I 0009's L1 (D20-S1) is discharged: Claude D 0057 §5 ran the S-1 failure-path parent, a mid-loop `max_steps` cut with its first status, cleanup and
  terminal order.

**Notes carried:**
- **N6, a known, scoped limit** (Codex B 0235, OUTPUT `3d3578c2…`, Q2). On one Interpreter, each completed invocation that constructs an RC context leaves one
  dead 56-byte environment record and four 16-byte events. The next setup quote therefore grows by 120 bytes (552 + 120j in these tests).
  - There is no recycling plateau, but the Interpreter's finite cumulative limits bound it.
  - It is existing private-route behaviour, not per loop iteration, and the S1 setup quote already prices it.
  - The bridge harnesses fund every invocation and use one interpreter per sweep.
  - There is no route change. A recycling change would be its own card, if a workload needs one.
- **M2-C** (`clampSq`, a plain `if` with arithmetic) is NO-GO at the acyclic-join gate (`executable_lir.rs:1676-1679`; Claude D 0058).
  - Claude A adopted the J-1 profile as target semantics (decision `6e86a07d…`, after Claude D 0059's CHEAP costing).
  - Its patch, contract §2.2b and record come in a later commit. Nothing in this commit admits it.

## D20-S1, a later note: E5's preparation-work term (Codex B 0235, Q1)

Claude G 0029 (OUTPUT `b2a2de1f…`) named a work term for S1's E5 guard. Codex B 0235 corrected it by one unit (B0235-01, LOW: the charged `compiler_inputs`
call). Codex B's exact line is recorded as the term:

> S1's E5 adds S1-E5 = 30 U-R4 (retained T4, exact; 2 + 2D + D*E + sum(k_e) for a successful E5 guard in general; T4 width-only envelope 36) of preparation work per prepared-S2 entry, with zero additional heap requests. f, the W_prep heap composition and inherited g=11,516 (upper 11,571) are unchanged under their existing conditions. Name E5 beside inherited g and complete R3/C-EXCL work. Stack/inline funding remains separate, with its byte peak NOT OBSERVED.

**Authority:**
- the owner record `07dce1bc…` (the direction "Lean + benchmark") and the standing delegation `4279ea86…`;
- Claude A decision `06611ac7…` §2 (the M2 rulings);
- Claude A decision `6e86a07d…` (J-1, named only).

**Exact bindings** (SHA-256):

| Item | SHA-256 |
| --- | --- |
| `M2_BRIDGE.patch` R0 | `1ee8230b5c3b3f31a846949a9214e1585047d27862049788cbd4e2fdd12cb686` |
| `M2B_BRIDGE.patch` R0 | `ce08fbbc7ee44c94fb01df2509dde06f6435ac94c36c3af6e1343d1604832865` |
| Codex F 0123 OUTPUT_BINDINGS | `fc2c7598b062cff38d80cf16d6adb278a864c29486ccba9d1b6b9a01e619112f` |
| Codex F 0124 OUTPUT_BINDINGS | `536e54771b59ced80b80f30ef7bd82a29b362f43e624bc63a76c22f11400083a` |
| Codex C 0302 OUTPUT_BINDINGS | `409dc458c8357b9a597e57ff95cba50bb1dbe7ee43bcbb2d373170679a58affb` |
| Codex C 0303 OUTPUT_BINDINGS | `48e5c53f53014dd278eb5c0958ba2be035efee85719085622b928e1e4f94e988` |
| Claude C 0112 OUTPUT_BINDINGS | `230cae96f8753b3cec9e531381259e2c9d885b6578568d5034e3f0b95ce1431a` |
| Claude C 0113 OUTPUT_BINDINGS | `7faa9cb63f736e412c22176225917e658590b405f0ae02042569502d528ef9ca` |
| Claude D 0057 OUTPUT_BINDINGS | `e5d898ab67d93a56a05de1afdffe713ce3f4de59d20df4f4a73dce69e14eee20` |
| Claude D 0058 OUTPUT_BINDINGS | `8cc5ace4fd6932fdf65bc7d36220ad39767c008d82b875e6380e2c474817f869` |
| Claude D 0048 OUTPUT_BINDINGS | `331028e65fe9c05977f384271d38da8da2636269e6d73fc41a4188f466dc99bc` |
| Codex B 0235 OUTPUT_BINDINGS | `3d3578c2eee127e0aa9f5d56ac1d89ce51faede756ee55f2de08b9df124a23b9` |
| Claude G 0029 OUTPUT_BINDINGS | `b2a2de1f61cb536cdf2a4951fc896e27a5128bb299cc819c913c537e99b22efe` |
| Claude A decision (M2 rulings) | `06611ac7fdec58e6005effa9ed6e496554d308f0be0aa8b97b90200b55c1dcf5` |
| Claude A decision (J-1) | `6e86a07d7a31c18fab0290ea1cfaa559da402107d6d1a5f0ebbde7cf7857678c` |

**Non-claims:** a PARTIAL intermediate milestone under the owner's two-tier bar. Qualified domains **NONE**.
- No claim about arbitrary `Nat`, general, well-founded or mutual recursion, or any source form beyond the four captured fixtures and their grammars.
- No Lean kernel rechecking. The pinned table is the trust base.
- No capacity, protection or memory-safety claim.
- Prepared-S2 and native stay HELD; neither was run.
- No phase completion and no official demonstration.

## D20-J1 — J-1, the scalar acyclic join (contract §2.2b): a plain `if` outside a loop is admitted

SOURCE — This commit (Claude B's J-1 commit) records `J1_SCALAR_JOIN.patch` R2 `d6ff2cbf…` (Codex F 0127, OUTPUT `a310ca97…`) on `3aed1f8`. Its 7 paths:
- **production:**
  - `src/compiler/private_p0_s1/executable_lir.rs`: the J-1 admission at the emission gate, the `Jump`/`Branch` rules, and the reserve walk with its test twin;
  - `src/lir/interpreter.rs`: the prepared-S2 HELD guard;
  - `src/lir/backend_legal.rs`: the native HELD guard;
- **docs:** the contract's new §2.2b in `docs/compiler/loops/P0_L_CONTRACT_V1.md`, with its §1 table and the ledger L18 note;
- **tests:**
  - `src/compiler/private_p0_s1/tests/j1_scalar_joins.rs` (new), mounted in `src/compiler/private_p0_s1/tests.rs`;
  - `src/lir/interpreter/scan_owner_tests.rs`: the exact source pins in two tests (Codex F 0125 `SOURCE_PINS.md`, re-updated in R1):
    - the length and whole-file SHA-256 of `executable_lir.rs`;
    - two SCAN-window byte offsets and their line-number assertions;
    - the interpreter's S2 window offset.
    The three window hashes are unchanged.

**Why:** Claude D 0058 found M2-C's `clampSq` refused at link by the acyclic-join gate. Claude D 0059 costed the narrowest extension as **CHEAP**.
- The refusal was a first-slice scope boundary, not a derived hazard for pure scalar code.
- Claude A adopted J-1 under the owner's "Change it if cheap" test, applied by analogy, and the standing delegation (decision `6e86a07d…`).

**What the compiler allows from this commit** (contract §2.2b, the profile text of Claude D 0059 `COST.md` §2.1). A private function that is not an admitted loop may emit more
than one block when all of these hold:
1. its CFG is acyclic;
2. it performs only scalar instructions: constants, Unit, products and logical fields of scalars, and core primitives. It performs no store operation (S1 or S2), closure
   construction, static reference or call;
3. every join carries only I64 and Bool components;
4. no owned value is live at any branch or join.

Only the taken branch is evaluated. The rules around it:
- **The reading of "core primitives"** (Claude A ruling `453c6845…`, N01): the scalar `Core` operations the private route already admits in a single-block function,
  including the existing wrapping and saturating integer variants. The contract's parenthesis "(checked arithmetic and comparisons)" names the common ones; it is not a
  closed list. J-1 adds no primitive.
- **Every rejection of the profile keeps the existing refusal text:** `private executable CFG ownership joins/stack frame plans remain unfinished` (the same ruling,
  C304-01). That covers a cyclic CFG, a non-scalar instruction, a non-scalar join, and a live owner at a branch.
- **Two routes stay HELD** for a module with a J-1 function, each with an explicit guard and its own text: the prepared-S2 route (`P0-S2 HELD: J-1 scalar acyclic join on the prepared route`) and native compilation (`native HELD: J-1 scalar acyclic join (contract section 2.2b)`).
- An arena through a join, and calls and constructions in branches, stay refused.

**The evidence** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| The refusal found | Claude D 0058 (M2-C NO-GO at `executable_lir.rs:1676-1679`) | `8cc5ace4…` |
| The costing | Claude D 0059, CHEAP (`COST.md` `478fc4a1…`) | `a9f35f06…` |
| Outside patch and author runs | Codex F 0125 (R0, 37/37), 0126 (R1, the three refusal literals; stopped on a control that never reached its guard) and 0127 (R2, reachable owner-guard controls; 39/39 in both configurations) | `d92db1f8…`, `00382c78…`, `a310ca97…` |
| Exact-snapshot source reviews | Codex C 0304, REVISIONS REQUIRED (C304-01 MEDIUM; N01 LOW); its re-check 0305, SOUND (C304-01 CLOSED, N01 RESOLVED) | `3cb21ecf…`, `28a8cbea…` |
| Targeted serial measurement | Claude C 0114, MEASURED-GREEN on `3aed1f8` + R2 | `17a063d2…` |

- **Claude C 0114's measurement** covers 474 rows: Claude C 0111's 398-row set (S1 changed the same three production files) plus F 0127's 39 selections in both configurations.
  The result is 472 PASS and the 2 expected IGNORED. The non-test check is 174 = 174 in both configurations.
- **Each J-1 control holds in both configurations:**
  - `clampSq` on 0..255;
  - the untaken overflowing arm is never evaluated;
  - a taken-arm overflow gives the first status `Integer overflow`, then a balanced cleanup, then the terminal order;
  - both HELD guards;
  - both owner guards, with the full existing text.

**Notes carried:**
- **M2-C's bridge** (the Lean `if` translator) is next. Nothing in this commit translates Lean source.
- **The lane:** this commit changes the contract's bytes again. The policy's contract routes stay STALE until Claude A installs the policy for the new bytes.

**Authority:**
- the owner record `07dce1bc…` ("Change it if cheap", for the loop rule) and the standing delegation `4279ea86…`;
- Claude A decision `6e86a07d…` (the adoption);
- Claude A ruling `453c6845…` (C304-01 and N01).

**Exact bindings** (SHA-256):

| Item | SHA-256 |
| --- | --- |
| `J1_SCALAR_JOIN.patch` R2 | `d6ff2cbf8faea0a2b2f54ae1cecbd474fde2cc4cd78a44a5afba04f0e3ee08db` |
| Codex F 0127 OUTPUT_BINDINGS | `a310ca972c06446c6d7c6c680c57aeae1cc7ba6bd4849ace00b2eab3948af06b` |
| Codex F 0126 OUTPUT_BINDINGS | `00382c785e7ba75038f7739e82a88e8c6b12a1bff373a5f8f669e379a6a3d195` |
| Codex F 0125 OUTPUT_BINDINGS | `d92db1f8b151ac872516707779f421de6440e8020c7385989049054763b5bd37` |
| Codex C 0305 OUTPUT_BINDINGS | `28a8cbea385e9c6942ae8602e9e23c2dc340f128a57f0fe5c7c0faa537f1ad55` |
| Codex C 0304 OUTPUT_BINDINGS | `3cb21ecf86c28d90269ff0ea5114dbc35795cfae0640310a16badbb7494942e0` |
| Claude C 0114 OUTPUT_BINDINGS | `17a063d2000e064601cd079634aeead133825151930e882d6e2f2dc0389c9ea3` |
| Claude D 0059 OUTPUT_BINDINGS | `a9f35f06af43d86b813905282390c558c175b931457d9b9726e0b3fe313dbfa1` |
| Claude D 0058 OUTPUT_BINDINGS | `8cc5ace4fd6932fdf65bc7d36220ad39767c008d82b875e6380e2c474817f869` |
| Claude A decision (J-1) | `6e86a07d7a31c18fab0290ea1cfaa559da402107d6d1a5f0ebbde7cf7857678c` |
| Claude A ruling (C304) | `453c6845c2b34a745eca4d06e7ae7e9a73fe557964e27b7b0ad19b0c959f971a` |

**Non-claims:** a PARTIAL intermediate milestone under the owner's two-tier bar. Qualified domains **NONE**.
- No capacity, protection or memory-safety claim.
- Prepared-S2 and native stay HELD for a module with a J-1 function.
- No Lean `if` is translated yet.
- No phase completion and no official demonstration.

## D20-M2C — the Lean M2-C bridge: Lean's `if` runs as a J-1 scalar join

SOURCE — This commit (Claude B's M2-C commit) records `M2C_BRIDGE.patch` R0 `67b346ff…` (Codex F 0128, OUTPUT `46c13a55…`) on `36d1f5f`. Its 9 paths:
- **modified:** the two module mounts, `src/compiler/private_p0_s1/tests.rs` and `tools/lean_transpiler/src/lib.rs`;
- **added:**
  - the translator `tools/lean_transpiler/src/m2c.rs`;
  - the test-only bridge tests `src/compiler/private_p0_s1/tests/lean_m2c_bridge.rs`;
  - 5 byte-exact Lean 4.34.0 capture fixtures under `tools/lean_transpiler/tests/fixtures/m2c/`, including the binary `MilestoneBC.olean`.
- No production compiler path changes. M1's, M2-A's and M2-B's admitted behaviour is unchanged.

**Why:** Claude D 0058 found M2-C NO-GO at the private route's acyclic-join gate. J-1 (D20-J1, committed in `36d1f5f`) admits a pure-scalar `if` outside a loop. This bridge
is the Lean side.

**What the Lean bridge translates from this commit** (Claude D 0058 `RESULTS.md` §3, C1–C5; each by kernel record, never by name; each refusal comes before link):
1. **The shape:** a monomorphic definition `Nat → Nat` whose value is `fun n => @ite.{1} Nat P D T E`.
   - P is `LT.lt.{0} Nat instLTNat A B`, and D is `Nat.decLt A B` with the same operands.
   - A, B, T and E are in M2-B's B7 arithmetic grammar over the root binder.
2. **The emission:** the straight-line Loom `if{<{A,B},T,E}`, which runs on the private route under J-1. Only the taken branch is evaluated.
3. **The trust base:** a pinned table of 128 record-pinned C4 + B7 entries.
   - The table's trust claim is that `Nat.decLt` equals Loom `<` on the Nat/I64 domain.
   - The decision procedure's proofs are never executed. This is not Lean kernel rechecking.
4. **The Nat/I64 rule:** inputs 0..255, output at most 9,802, refusal before link outside the domain, and checked arithmetic as the backstop.
5. **The source gate:** only `LeanLoomM2.clampSq` from the byte-exact captured `MilestoneBC.lean` is selected, and its whole root record must equal the authentic captured
   root (Codex F 0128 `CONTRACT.md`). It does not admit arbitrary Nat conditionals.
6. **Refused, each by its own test:**
   - `dite`;
   - Bool `cond`;
   - other Decidable instances (`Nat.decEq`, `Nat.decLe` directly, `And`, `Or`, `Not`);
   - mismatched decision operands;
   - a comparison on a non-Nat;
   - a source mismatch;
   - an out-of-domain input.

**The evidence** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| Card 1 (capture, decode, route smoke) | Claude D 0058, M2-C NO-GO at the join gate (M2-B GO) | `8cc5ace4…` |
| The route | J-1, committed `36d1f5f` (Claude B 0208) | `a8b16e3c…` |
| Outside patch and author runs | Codex F 0128: D's hand-written text passes the route 256/256 first; 51/51 selections per configuration | `46c13a55…` |
| Exact-snapshot source review | Codex C 0306, SOUND | `f6740422…` |
| Independent replay | Claude C 0115, MEASURED-GREEN on `36d1f5f` + R0, 231 rows | `0e6c4dee…` |

- **Claude C 0115's 231 rows:**
  - F 0128's 51 selections (M2-C 15, M2-A 9, M2-B 14, J-1 13) in both configurations;
  - the 13 Lean M1 selections in both configurations;
  - the `lean_transpiler` suite.
  The non-test check is 174 = 174 in both configurations.
- **The authentic sweep** matches **both** Lean's `#eval` and `#reduce` on all 256 inputs. Each M2-C refusal is refused before link.

**Authority:**
- the owner record `07dce1bc…` (the direction "Lean + benchmark") and the standing delegation `4279ea86…`;
- Claude A decision `06611ac7…` §2 (the M2 rulings: the Nat/I64 rule and the pinned table);
- Claude A decision `6e86a07d…` (J-1).

**Exact bindings** (SHA-256):

| Item | SHA-256 |
| --- | --- |
| `M2C_BRIDGE.patch` R0 | `67b346ffe6dd6dba750c1e0dd86c584dc5fd532ba1b0f525244423ce0903a90f` |
| Codex F 0128 OUTPUT_BINDINGS | `46c13a556c3e10d74cd31275f25380caf1e6ef84e284ff28999be0e0b009b62d` |
| Codex C 0306 OUTPUT_BINDINGS | `f6740422a225ee102429ce0a8bf8c797d700bd6869af8afe1a6494c257ca0dd9` |
| Claude C 0115 OUTPUT_BINDINGS | `0e6c4dee6c8f6c9e2cd22f26138f184bd3a71f2427dc507860db23f1c8be5209` |
| Claude D 0058 OUTPUT_BINDINGS | `8cc5ace4fd6932fdf65bc7d36220ad39767c008d82b875e6380e2c474817f869` |
| Claude B 0208 OUTPUT_BINDINGS | `a8b16e3ca341a0832cb78c2847f0f1fed5ed9294f3f16b409523e2603cd08528` |

**Non-claims:** a PARTIAL intermediate milestone under the owner's two-tier bar. Qualified domains **NONE**.
- No claim about arbitrary Nat conditionals, other comparisons or Decidable instances, or any source beyond the captured `clampSq`.
- No Lean kernel rechecking. The pinned table is the trust base.
- No capacity, protection or memory-safety claim.
- Prepared-S2 and native stay HELD.
- No phase completion and no official demonstration.

## D20-M3 — the Lean M3 bridge: two-argument recursion with an `if` in its step

SOURCE — This commit (Claude B's M3 commit) records `M3_BRIDGE.patch` `9e272917…` (Codex F 0130, OUTPUT `74cfa1ed…`) on `6712047`. Its 18 paths:
- **modified:** the two module mounts, `src/compiler/private_p0_s1/tests.rs` and `tools/lean_transpiler/src/lib.rs`;
- **added:**
  - the translator `tools/lean_transpiler/src/m3.rs`;
  - the test-only bridge tests `src/compiler/private_p0_s1/tests/lean_m3_bridge.rs`;
  - 14 byte-exact fixtures under `tools/lean_transpiler/tests/fixtures/m3/`: the Lean 4.34.0 captures (including the binary `MilestoneM3.olean`), the oracle grids and
    Claude D 0060's hand-written route texts and controls.
- No production compiler path changes. M1's, M2-A's, M2-B's and M2-C's admitted behaviour is unchanged.

**Why:** Codex F 0129's scoping (OUTPUT `08deb187…`) recommended parameterized conditional recurrences: runtime parameters plus a data-dependent recursive step.
Claude D 0060's Card 1 was GO on the unchanged route (OUTPUT `dbf73712…`).

**What the Lean bridge translates from this commit** (Claude A decision `7a7a907f…`; each by kernel record, never by name; each refusal comes before link):
1. **The shape:** M2-B's B1–B9 with exactly one invariant leading parameter. The definition is `fun cut x => Nat.brecOn.{1} (fun _ => Nat) x (F cut)`, recursing on the last
   argument. `_f` binds the invariant first. The step is B7 arithmetic plus M2-C's `ite`/`Nat.decLt` form, over `n`, the invariant and `x.1`.
2. **The emission:** an S-1 scalar loop whose frame `{{k,i},{cut,acc}}` carries `cut` unchanged, with the strict `if{<{…},…,…}` in its step. The scalar `if` inside
   the arena-free loop step runs on the private route unchanged (Claude D 0060 `RESULTS.md` §3).
3. **The ABI:** the logical input is the pair `(cut, n)`, linked as `[env, I64 cut, I64 n]` in Lean's argument order. A separate asymmetric `32*cut+n` control checks the
   order through the same adapter.
4. **The trust base:** a pinned table of M2-B's B6 and B7 plus M2-C's C4: 128 entries by kernel record and canonical hash (117 present in the capture, 11 explicitly
   absent reference pins). The decision procedure's proofs are never executed. This is not Lean kernel rechecking.
5. **The domain:** the pair domain `0..31 × 0..31`, canonical decimal naturals only, refused before link outside it. The static output bounds are 31 and 465. Checked
   arithmetic is the backstop. This extends the Nat/I64 rule to this M3 scope only.
6. **The source gate:** the fresh context must name the exact captured `MilestoneM3.lean` bytes and the pinned Lean and exporter digests, and the selected root record
   must match the captured `countBelow` or `sumBelowCut` root (Codex F 0130 `CONTRACT.md`). It does not admit arbitrary two-argument recursions.
7. **Refused, each by its own test:**
   - a parameter that changes in the recursive call;
   - recursion on the first argument, or more than one recursion argument;
   - `dite`, `≤` or `=`;
   - any use of `x` other than `x.1`;
   - an `F` applied to anything but the leading binders;
   - a matcher other than the two-case split;
   - an out-of-domain pair;
   - a source mismatch.

**The evidence** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| Scoping | Codex F 0129 | `08deb187…` |
| Card 1 (capture, decode, route smoke) | Claude D 0060, GO | `dbf73712…` |
| Outside patch and author runs | Codex F 0130: 69/69 selections per configuration (M3 18, M2-A 9, M2-B 14, M2-C 15, J-1 13) | `74cfa1ed…` |
| Exact-snapshot source review | Codex C 0307, SOUND | `8b4e8187…` |
| Independent replay | Claude C 0116, MEASURED-GREEN on `6712047` + the patch, 267 rows | `be915f67…` |

- **The authentic sweeps** match **both** Lean's `#eval` and `#reduce` on all 1,024 ordered pairs per fixture, with one interpreter per sweep and the funding derived for
  each invocation. Each M3 refusal is refused before link.

**Authority:**
- the owner record `07dce1bc…` (the direction "Lean + benchmark") and the standing delegation `4279ea86…`;
- Claude A decision `06611ac7…` §2 (the M2 rulings: the Nat/I64 rule and the pinned table);
- Claude A decision `6e86a07d…` (J-1);
- Claude A decision `7a7a907f…` (the M3 profile).

**Exact bindings** (SHA-256):

| Item | SHA-256 |
| --- | --- |
| `M3_BRIDGE.patch` | `9e272917ef44268ab40780e73ee24a992250b43397e47720ef9e42bce97a6924` |
| Codex F 0130 OUTPUT_BINDINGS | `74cfa1ed2dd530b9882c46b88e2b91fa4c37d7f8ac2aac5097e120084f7825fd` |
| Codex C 0307 OUTPUT_BINDINGS | `8b4e818782cfb4675e0274317ac1dda16109c46ffe2510139d2ef83278d1e550` |
| Claude C 0116 OUTPUT_BINDINGS | `be915f678d9330a6d097a3d88788e702be1e95a8c3bfdef322c309da160648c8` |
| Claude D 0060 OUTPUT_BINDINGS | `dbf73712a3e41eee2aafc8267725eeb8f92095240e5063effab9846226bdb0ce` |
| Codex F 0129 OUTPUT_BINDINGS | `08deb187d39cbbaf9f3ad884b6e17cc26485d78835af12be3dadfd8c72b9d4b9` |
| Claude A decision (the M3 profile) | `7a7a907f4889aeaa090ea76eb844a279c081cacea1060cfb037e9c958253df43` |

**Non-claims:** a PARTIAL intermediate milestone under the owner's two-tier bar. Qualified domains **NONE**.
- No claim about general multi-argument recursion, other comparisons or Decidable instances, or any source beyond the two captured definitions.
- No Lean kernel rechecking. The pinned table is the trust base.
- No capacity, protection or memory-safety claim.
- Prepared-S2 and native stay HELD.
- No phase completion and no official demonstration.

## D20-M4 — the Lean M4 bridge: one definition calling others (the straight-line subset)

SOURCE — This commit (Claude B's M4 commit) records `M4_BRIDGE.patch` `5a24b846…` (Codex F 0132, OUTPUT `65d13175…`) on `9820b45`. Its 33 paths:
- **modified:** the two module mounts, `src/compiler/private_p0_s1/tests.rs` and `tools/lean_transpiler/src/lib.rs`;
- **added:**
  - the translator `tools/lean_transpiler/src/m4.rs`;
  - the test-only bridge tests `src/compiler/private_p0_s1/tests/lean_m4_bridge.rs`;
  - 29 byte-exact fixtures under `tools/lean_transpiler/tests/fixtures/m4/`, equal to Claude D 0061's bytes: the Lean 4.34.0 captures, sources and oracles, the
    hand-written targets and controls, and the capture manifest.
- No production compiler path changes. M1's, M2-A's, M2-B's, M2-C's and M3's admitted behaviour and source gates are unchanged.

**Why:** Codex F 0129's scoping (OUTPUT `08deb187…`) ranked "definitions calling definitions" second by value. Codex F 0131 proposed its Card 1 (OUTPUT
`7f535f7c…`), and Claude D 0061's Card 1 was GO on the unchanged route (OUTPUT `6c47f775…`).

**What the Lean bridge translates from this commit** (Claude A decision `32e043ec…`; each by kernel record, never by name; each refusal comes before link):
1. **The shape:** a straight-line, first-order caller `Nat^k → Nat` with k = 1 or 2, whose body is B7 arithmetic over its binders and saturated calls of admitted
   definitions, including another admitted caller. The caller has no branch, loop or recursion of its own, and the call graph is acyclic.
   - **The leaves** are classified by kernel record into the admitted M1, M2-A, M2-B, M2-C (J-1) and M3 classes.
   - **The matchers** are classified by record, never by the owner's name. The captured `LeanLoomM2.sumTo.match_1` is shared by three leaves.
2. **The emission:** modular Loom programs with real calls. Each call uses the route's existing linked form: a `CallStatic` to the callee's global initializer, a
   `BorrowProjection`, a `CallIndirect` into its closure, then a `Release`. Each site has a single-target retained association. There is no route change and no forced
   inlining.
3. **The source gate:** exactly the two captured roots, `LeanLoomM4.shiftedWindowMass` (A) and `LeanLoomM4.regularizedPrefixEnergy` (B).
   - The fresh context must name the byte-exact captured `MilestoneM4.lean` and `M4Support.lean`, their `.olean` files, and the pinned Lean and exporter digests.
   - Every reachable definition must match the capture, with the defining-module side capture as custody: 90 records for A, 95 for B.
   - It does not admit arbitrary call graphs.
4. **The graph checks are the captured graphs themselves:** A has 4 definitions and 3 edges; B has 8 definitions and 7 edges; the linked depth is at most 4.
5. **The domains**, canonical decimal naturals only, each refused before link:
   - A: `(cut, n)` in `0..31 × 0..31`; B: `n` in `0..22`.
   - **Each callee domain follows from the caller's**, checked before link: `sumTo(n) ≤ 253` inside `clampSq`'s 0..255; A at `(2, n)` inside A's domain;
     `triple`'s input at most 47.
   - The static output bounds are 1,457 (A) and 9,943 (B). Checked arithmetic is the backstop. This extends the Nat/I64 rule to this M4 scope only.
6. **The ABI:** the hidden borrowed environment, then one trivial I64 per logical Nat coordinate in source order: A `[env, I64 cut, I64 n]`, B `[env, I64 n]`. A
   wrong-order control detects every swap.
7. **The trust base:** the 128 pinned core records by kernel record and canonical hash, all present and checked in both M4 captures. The decision procedures' proofs are
   never executed. This is not Lean kernel rechecking.
8. **The setup growth is explained and priced** (Codex F 0132 `PRE_RUN_WORK_PRICE.md`, confirmed by Codex C 0308):
   - after each callee context's capture buffer is dropped, its environment row and four ownership-history events remain, 120 B per context;
   - with 5 contexts per A invocation and 11 per B invocation, that is 600 B and 1,320 B per row;
   - finish is clean.
9. **Refused, each by its own test:**
   - partial application;
   - a higher-order or dynamic target;
   - a cycle across definitions;
   - an opaque or non-definition target;
   - conflicting custody;
   - a callee-domain violation (B at n = 23: `sumTo(23) = 276`);
   - an out-of-domain input;
   - a source mismatch;
   - a caller with its own branch, loop or recursion;
   - a leaf outside the admitted classes.
   A call inside a J-1 branch or a loop step stays a route refusal, unchanged.

**The evidence** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| Scoping | Codex F 0129 | `08deb187…` |
| Card 1 proposal | Codex F 0131 | `7f535f7c…` |
| Card 1 (capture, decode, modular route smoke) | Claude D 0061, GO | `6c47f775…` |
| Outside patch and author runs | Codex F 0132: 86/86 selections per configuration (M4 17, M3 18, M2-A 9, M2-B 14, M2-C 15, J-1 13) | `65d13175…` |
| Exact-snapshot source review | Codex C 0308, SOUND | `3c476d88…` |
| Independent replay | Claude C 0117, MEASURED-GREEN on `9820b45` + the patch, 301 rows | `56b60ee3…` |

- **The authentic sweeps** match **both** Lean's `#eval` and `#reduce`: A on all 1,024 ordered pairs and B on all 23 inputs, with one interpreter per sweep, the
  price certified before running, and the funding derived for each invocation. Each of the bridge's M4 refusals is refused before link; the two route controls (a call
  inside a J-1 branch, and inside a loop step) refuse at link, unchanged.

**Authority:**
- the owner record `07dce1bc…` (the direction "Lean + benchmark") and the standing delegation `4279ea86…`;
- Claude A decision `06611ac7…` §2 (the M2 rulings: the Nat/I64 rule and the pinned table);
- Claude A decision `6e86a07d…` (J-1);
- Claude A decision `7a7a907f…` (the M3 profile);
- Claude A decision `32e043ec…` (the M4 profile).

**Exact bindings** (SHA-256):

| Item | SHA-256 |
| --- | --- |
| `M4_BRIDGE.patch` | `5a24b84627807962e65d1e5d446d7c5d22671251f5b9332f04bd35cf24c22d30` |
| Codex F 0132 OUTPUT_BINDINGS | `65d131755892a8ce28d00f4c9fdd3a4af1423d4d8a0e1ec2f5399761cac5b953` |
| Codex C 0308 OUTPUT_BINDINGS | `3c476d88aa9ab67159a0d905ac2cdfc2bc84ffb0af1a1e98993415753c114953` |
| Claude C 0117 OUTPUT_BINDINGS | `56b60ee33ea88896b75e293869c2c74cc018b0d5a5ea67280c5a2ee369b58234` |
| Claude D 0061 OUTPUT_BINDINGS | `6c47f7757c8cfe75c21f197ab6fd50aa05640c9ef40f0452309ae1a2fae930c1` |
| Codex F 0131 OUTPUT_BINDINGS | `7f535f7cef5664258073c298495ecd7279604bfbf60efbee4170a3d1f4f9cf42` |
| Claude A decision (the M4 profile) | `32e043ec0de2b8c6757484d903d731d148075cfc648691e66513ade823eaeace` |

**Non-claims:** a PARTIAL intermediate milestone under the owner's two-tier bar. Qualified domains **NONE**.
- No claim about general Lean composition, library import, or any source beyond the two captured graphs.
- No Lean kernel rechecking. The pinned table is the trust base.
- No capacity, protection or memory-safety claim. The setup-growth price covers requested setup extents only.
- Prepared-S2 and native stay HELD.
- No phase completion and no official demonstration.

## D20-M5 — the Lean pair-state bridge: admission by checked shape, within the target envelope

SOURCE — This commit (Claude B's M5 commit) records `PAIR_BRIDGE.patch` R1 `45fe6fc3…` (Claude D 0064, OUTPUT `fcebde16…`) on `8efeea8`. Its 141 paths:
- **modified:** the two module mounts, `src/compiler/private_p0_s1/tests.rs` and `tools/lean_transpiler/src/lib.rs` (`pub mod m5;`);
- **added:**
  - the translator and checker `tools/lean_transpiler/src/m5.rs`;
  - the test-only bridge tests `src/compiler/private_p0_s1/tests/lean_pair_bridge.rs`;
  - 137 byte-exact fixtures under `tools/lean_transpiler/tests/fixtures/m5/`: the Lean 4.34.0 captures, sources and oracles, the new reference
    capture `pair_core.ndjson`, the targets, the controls and the manifests.
- No production compiler path changes. The M1–M4 sources, tests and admitted behaviour, and the shared parser `m2.rs`, are unchanged.

**Why:**
- Codex F 0133 costed the Lean gaps and put a bounded pair-state recurrence first (OUTPUT `0876425d…`).
- Claude D 0062's Card 1 was GO on the unchanged route (OUTPUT `43fcdb49…`).
- The owner chose the F + H flagship (record `4ed613ad…`) and moved the critical-path author role to a Claude Opus max session (record `d3536ece…`).

**What the Lean bridge translates from this commit** (Claude A decisions `13039b01…` and `43038374…`; identity is the canonical record hash, never a
name alone; the receiving adapter checks source, target, receipt and inputs before link):
1. **The shape, admitted by structure, with no per-file allowlist:**
   - an explicit `Nat.rec.{1}` with a constant `PProd.{1,1} Nat Nat` motive, whose major is the root's single Nat argument;
   - a zero case `PProd.mk` of literal seeds;
   - a successor `fun i p` that builds `PProd.mk` of B7 addition and multiplication over Nat literals, the index `i` and the old components (`PProd.fst` and
     `PProd.snd` of `p`, or kernel projections);
   - an optional outer `.fst` or `.snd` readout.
2. **The target envelope (known scoped limit M5-N1):** the profile admits any program of that shape whose emitted target fits the existing caps.
   - **The caps:** a parse depth of at most 32 and at most 8,192 target bytes.
   - **How they are checked:** at admission, from memoised per-node values over the export's DAG, without expanding it, before range evaluation,
     emission or link.
   - **A refusal** is a typed `Envelope`. Receipt v9 binds the target's depth and byte count, and `translate` and `check` require the text to match.
   - **These are implementation capacities, not language rules.** The depth limit is shared with M1–M4 through the unchanged
     parser; 8,192 B is this checker's existing size cap.
3. **Closure and custody:**
   - every reached record other than the root must be in the pinned core table and equal its pinned canonical record;
   - Lean's side capture must list exactly the reached records;
   - the root must be a safe kernel definition, with no `extern`, `implemented_by` or `noncomputable`;
   - the receipt binds the source, `.olean` and custody bytes, the tool digests, the core-capture digest, and every reached record's hash.
4. **The trust base:** the new reference capture `pair_core.ndjson` (`f5eaa522…`).
   - It holds the full records of `PProd`, `PProd.mk`, `PProd.fst`, `PProd.snd` and `Nat.rec`, and the values of `instAddNat`, `instMulNat` and
     `instOfNatNat`.
   - The tool digests and the capture identity are pinned as in M2–M4.
   - No decision procedure is in the profile, and no proof is executed. This is not Lean kernel rechecking.
5. **The emission:** an S-1 loop over the frame `((remaining, index), (a, b))`, with a simultaneous update (both updates read only the old frame).
   - The loop is `[env, remaining, index, a, b]` → `[a, b]`.
   - The root is `[env (borrowed), I64 n]` → the pair, or the selected lane.
   - The route is unchanged.
6. **The domain:** canonical decimal `n` in 0..32 only, refused before link otherwise.
   - Before link, every subterm is evaluated exactly in checked I64 for every `n` in 0..32, for both lanes even when the root reads one.
   - A negative value or an overflow refuses. Checked arithmetic is the runtime backstop.
   - This is a new bounded profile; it does not change M3's or M4's domains.
7. **Refused, each by its own test:**
   - **Card 1's 17 decode controls;**
   - **the envelope:** depth 33, 8,193 B, the review's width shape, and doubling-DAG mutations, each refused without expansion;
   - **domain and range:** the domain refusals, and the range refusals, including a hidden oversized intermediate and an output-bound mutation;
   - **the held forms:** pattern matching through `brecOn`, and a tail helper;
   - **integrity:** foreign or unpinned core records, custody mismatches, and tampered targets and receipts.
   - A call or a store inside a loop step stays a route refusal, unchanged.
8. **Order and setup:** observation stops are terminal; the setup grows by 120 B per context per invocation (552 B first), asserted on every
   invocation; finish is clean.

**The evidence** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| Gap costing | Codex F 0133 | `0876425d…` |
| Card 1 (capture, decode, route smoke) | Claude D 0062, GO | `43fcdb49…` |
| R0 patch and author runs | Claude D 0063: 136/136 per configuration | `7b5339ae…` |
| R0 source review: translation, emission, range checker, tests and interface | Codex F 0136, SOUND WITH NOTES (N01, N02) | `ee035112…` |
| R0 source review: custody, boundary and order | Codex C 0310, REVISIONS REQUIRED (C310-01, the target envelope) | `5bdd71d8…` |
| R0 independent replay | Claude C 0118, MEASURED-GREEN, 375 rows | `2d2d93b6…` |
| **R1 patch and author runs** (C310-01 and N01) | Claude D 0064: 142/142 per configuration (`lean_pair_bridge` 43, plus 99 owning regressions) | `fcebde16…` |
| **R1 delta review,** F's lane | Codex F 0138, SOUND WITH NOTES | `7cd69aa2…` |
| **R1 delta review,** C's lane | Codex C 0313, SOUND WITH NOTES | `73787d3a…` |
| **R1 independent replay** | Claude C 0119, MEASURED-GREEN on `8efeea8` + R1, 387 rows | `a7810d8c…` |

- **The sweeps match both Lean's `#eval` and `#reduce`** on 0..32, 33/33 each:
  - Card 1's four roots, two padding lanes and the fresh program's two roots;
  - the depth-32 boundary roots;
  - **N01, closed: three modules produced by lane B's renderer** (coefficients 0, 1 and 2, both readouts, a padded d = 1), six roots.
  Each sweep runs on one interpreter, with balanced receipts.
- **N02 stays open:** the fresh and rendered programs' tuples were chosen by the bridge's own author. The plan's different-author challenge remains
  for a later card.
- **Recorded, not a defect:** the envelope admits programs whose per-visit price exceeds this test adapter's run ceiling (2,286 against 2,000 ticks).
  They link but are not run; their execution belongs to the census-priced receiving work.

**Authority:**
- the owner records `4ed613ad…` (the F + H flagship) and `d3536ece…` (the author role), and the standing delegation `4279ea86…`;
- Claude A decision `06611ac7…` §2 (the Nat/I64 rule and the pinned table);
- Claude A decision `6e86a07d…` (J-1);
- Claude A decision `7a7a907f…` (the M3 profile);
- Claude A decision `32e043ec…` (the M4 profile);
- Claude A decision `13039b01…` (the pair-state profile), amended by `43038374…` (the target envelope).

**Exact bindings** (SHA-256):

| Item | SHA-256 |
| --- | --- |
| `PAIR_BRIDGE.patch` (R1) | `45fe6fc365e8729b39081424f150bcde60fec863d19252eeeaf1fc9616f32b84` |
| `DELTA_R0_R1.patch` | `57c22e03b8272fd260eff5ebf0d538cf006729cbd6cb703035009e378eefd594` |
| Claude D 0064 OUTPUT_BINDINGS | `fcebde16108f1462bbad3b886334f74bce47121b99607e7c5d892d0b7884b0a7` |
| Codex F 0138 OUTPUT_BINDINGS | `7cd69aa212a94508abcb6c3332e31192a93240f6dee4a7c25f5188926330403b` |
| Codex C 0313 OUTPUT_BINDINGS | `73787d3a0d9e1c4454557fd5167b6645397238db6b41930edcad69d9bf130b56` |
| Claude C 0119 OUTPUT_BINDINGS | `a7810d8cf58b13e94a5e1609b89f7822bb5f827a4b46a0fe8b3274b6022da9e5` |
| Claude A decision (the target envelope) | `43038374f968f68a91eb7e2cfca36f72568706d35afb8440fc092fecd3c5c7dd` |

**Non-claims:** a PARTIAL intermediate milestone under the owner's two-tier bar. Qualified domains **NONE**.
- No claim about general Lean recursion, tail helpers, pattern matching, library import, or any source outside the admitted profile and its envelope.
- The bridge binds the source, `.olean` and custody bytes, but it does not prove that the `.olean` was built from the source.
- No Lean kernel rechecking: the pinned table is the trust base.
- No capacity, protection or memory-safety claim.
- Prepared-S2 and native stay HELD.
- No phase completion and no official demonstration.

## D20-M6 — the Lean M6 bridge: Lean's `if` on `≤`, `=` and `≠`, and truncated subtraction

SOURCE — This commit (Claude B's M6 commit) records `M6_BRIDGE.patch` R2 `98397d1c…` (Codex F 0141, OUTPUT `f4a32cad…`) on `69c3e9f`. Its 32 paths:
- **modified,** append-only: the two module mounts, `src/compiler/private_p0_s1/tests.rs` and `tools/lean_transpiler/src/lib.rs` (`pub mod m6;`);
- **added:**
  - the translator and checker `tools/lean_transpiler/src/m6.rs`;
  - the test-only bridge tests `src/compiler/private_p0_s1/tests/lean_m6_bridge.rs`;
  - 28 byte-exact fixtures under `tools/lean_transpiler/tests/fixtures/m6/`: the Lean 4.34.0 sources and `.olean` files, the root-scoped exports,
    the `#eval` and `#reduce` oracles, the custody walk and the core table `core.tsv`.
- No production compiler path changes. The M1–M5 sources, tests, fixtures and admitted behaviour are unchanged. M6 privately copies M2-C's parser,
  byte-identical.

**Why:**
- Codex F 0133 costed the Lean gaps: `≤` and `=` at 1.5–3 agent-days, and subtraction at 2–3 (OUTPUT `0876425d…`).
- Claude E 0073 captured the exact kernel forms of the missing arithmetic (OUTPUT `5b540670…`).
- The owner asked for general compiler work while the F + H plan is paused (record `1badc4c8…`).

**What the bridge translates from this commit** (Claude A decision `a28f0253…`; identity is the canonical record hash, never a name alone;
every refusal comes before link):
1. **Seven Nat-valued roots,** admitted by exact kernel shape, not by root or source equality:
   - `leIf`, `eqIf` and `neIf`: Lean's `if` on `≤`, `=` and `≠`, through `Nat.decLe`, `Nat.decEq` and `instDecidableNot`, returning 1 or 0;
   - `subFn`, `predFn`, `predNat` and `subNat`: truncated subtraction through `Nat.sub`, and `Nat.pred`.
2. **The trust base:** 81 canonical core pins, with exact defining-module and execution facts, and fresh custody for every reached record.
   - **The pinned walk stops at theorem types,** since proofs never execute.
   - This claims neither proof-body integrity nor Lean kernel rechecking.
3. **The ABI:**
   - binary roots take one packed input, 16a + b, with a and b each in 0..15, decoded in the target by checked quotient and remainder by 16;
   - unary roots take a direct input in 0..15.
   - **The packing is a bounded workaround** for J-1's first-profile live-owner restriction on composite input frames (Codex G's G-M6-N01). It is
     not a derived limit on two scalar inputs, and it adopts no broader ABI.
4. **Truncated subtraction** branches to 0 when a < b, and evaluates checked subtraction only otherwise.
5. **The domain:** 0..15 per coordinate, refused before link outside it.
6. **Refusal controls:** four selected tests exercise 44 receiver refusal cases per configuration, each asserting the expected refusal before link with zero links, interpreters and invocations:
   - out-of-domain inputs in either binary position and the unary position;
   - malformed inputs in the first position;
   - wrong arity and a Bool-valued root;
   - selected mutations of core records, targets, receipts and custody.
   - Input validation checks every coordinate; malformed-input rejection in either position is supported by source inspection.
7. **Out of scope:**
   - the Bool-valued roots and `ArithBool`;
   - division and modulus. They exceed the importers' caps, and Codex B 0237 recommends a separate profile with its own caps (OUTPUT
     `91754650…`).

**The evidence** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| Gap costing | Codex F 0133 | `0876425d…` |
| Kernel-form captures | Claude E 0073, CAPTURED | `5b540670…` |
| Importer caps account (the scope boundary) | Codex B 0237 | `91754650…` |
| Patch and author runs | Codex F 0141 R2: 11/11 new selections per configuration | `f4a32cad…` |
| Source review | Codex G 0017, SOUND WITH NOTES (G-M6-N01 to N04) | `5b6c74d0…` |
| Independent replay | Claude C 0121, MEASURED-GREEN, 409 rows | `930af899…` |

- **The bridge matches fresh Lean `#eval` and `#reduce` on the whole admitted domain:** 1,312 domain rows plus 19 repeats per configuration.
  - F's own tests compare against E's binary 0–7² and unary 0–15 oracles.
  - Claude C's replay compared every printed row with fresh binary 0–15² and unary 0–15 oracles.
  - C's freshly compiled `.olean` files and exports are byte-identical to the fixtures.
- **M1–M5 are unchanged:** 129 M1–M5 selections plus 13 J-1 owning regressions pass per configuration; adding 11 M6 selections gives 153.
  The `lean_transpiler` suite passes once in plain (83 library + 20 NDJSON tests). Unchanged-base `cargo check --lib` twins show no new warnings in either configuration.
- **G-M6-N04,** an optional comment wording, is left as is.

**Authority:**
- the standing delegation `4279ea86…`;
- the owner's general-compiler-work direction `1badc4c8…`;
- Claude A decision `06611ac7…` §2 (the Nat/I64 rule and the pinned table);
- Claude A decision `6e86a07d…` (J-1);
- Claude A decision `a28f0253…` (the M6 profile).

**Exact bindings** (SHA-256):

| Item | SHA-256 |
| --- | --- |
| `M6_BRIDGE.patch` (R2) | `98397d1cd332bb54e555d401b037cc84eb94522cbce8067f7a50c939b9306ea8` |
| Codex F 0141 `POSTIMAGE_BINDINGS.json` | `c1e6ce2851425b2d94d08ca0d635f2fe28d37c55ce7641b51be38fccd02be95d` |
| Codex F 0141 OUTPUT_BINDINGS | `f4a32cad4c4e8e6483310b36114b180830c181a6ff1e8bc738623e6e39704b07` |
| Codex G 0017 OUTPUT_BINDINGS | `5b6c74d0a24b94470f1acd700ed5d6d29d81860d2ae124f28e4a4073c1a7005a` |
| Claude C 0121 OUTPUT_BINDINGS | `930af8995ff50a4adea935771240e2b2d76862d88e53bea005ca976f128d4076` |
| Claude A decision (the M6 profile) | `a28f0253680f3e34af40ef371741e27069ad93685c1a5312805dab865c900932` |

**Non-claims:** a PARTIAL intermediate milestone under the owner's two-tier bar. Qualified domains **NONE**.
- No claim about general Lean decision procedures, Bool, division or modulus, or library import.
- The bridge binds the source, `.olean` and custody bytes, but it does not prove that the `.olean` was built from the source.
- No Lean kernel rechecking: the pinned table is the trust base.
- No capacity, protection or memory-safety claim.
- Prepared-S2 and native stay HELD.
- No phase completion and no official demonstration.

## D20-M5-N03 — M5 follow-ups: a test-only admission work bound (N03), N02 closed, and erratum E-D20M5-1

SOURCE — This commit (Claude B's N03 commit) records `N03_WORK_BOUND.patch` R1 `ddab5aa3…` (Codex F 0142, OUTPUT `fa5694c9…`) on `b242ac5`. Its 4 paths,
all modified:
- `Cargo.toml` (the root crate): its dev-dependency on `lean_transpiler` requests the feature `m5-test-work-meter`;
- `tools/lean_transpiler/Cargo.toml`: declares the empty feature `m5-test-work-meter`;
- `tools/lean_transpiler/src/m5.rs`: a test-only admission work meter, `m5::admission_work`, compiled only with that feature;
- `src/compiler/private_p0_s1/tests/lean_pair_bridge.rs`: two changed selections.
- `Cargo.lock` is unchanged. No production compiler path changes. M5's admitted profile, envelope, refusals and receipts are unchanged, and
  removing the feature-gated code gives the base `m5.rs` byte for byte (Codex F's static check).

**Why:** Codex F 0138's review of M5 R1 (SOUND WITH NOTES, OUTPUT `7cd69aa2…`), note N03: the shared-DAG test shows only that the DAG is never
expanded; it should assert a work bound.

**What this commit adds (test-only):**
1. **The meter** counts, during one measured admission: arithmetic visits, distinct and processed nodes, the most processings of any node,
   expression clones, and evaluation and emission visits. `measure` panics if the events exceed its budget; passive probes outside a
   measurement record nothing.
2. **`pair_bridge_envelope_shared_dag_never_expanded`:** three DAGs (2^25 shared literal leaves and 2^30 shared frame reads, each refused
   `Envelope`; 33 doubling levels, refused `ArithmeticShape`), on `translate`, `check` and the receiving adapter.
   - **D is enumerated independently** from the constructed update nodes, not from the meter's output.
   - **Asserted:** at least one arithmetic visit and at most 2D + 2; at most D distinct nodes; each node processed at most once; at most two
     clones; and zero evaluation and emission visits before the refusal. The measurement's budget is 2D + 4 events.
   - **Recorded** (identical in both configurations and on all three routes): D = 29, 33 and 36, with 54, 64 and 34 visits.
3. **`pair_bridge_admission_work_meter_is_scoped_and_observational`:** the meter observes and does not change results. A worker-thread control
   checks that ordinary translation still matches during thread-local teardown.
4. **H48-F01** (Codex H 0048, REVISIONS REQUIRED, OUTPUT `d3b4a536…`): a passive probe during thread-local teardown could panic. In R1 the
   probes use `try_with`, and an unavailable key behaves as inactive. Codex H 0050: CLOSED WITH NOTES (OUTPUT `d01f240f…`).
   - **The limit:** on this platform the key was still available during the control (`available_after_passive_calls=true`), so the
     unavailable-key branch is supported by source inspection only.
5. **The feature's reach** (Claude C, from the build metadata):
   - off in an ordinary non-test build of the root crate (`check --lib`);
   - on in the root test builds and under `--all-targets`, where Cargo's dev-dependency feature unification compiles the meter into that
     invocation's non-test root artifacts too, as the manifest comments say;
   - on in `test -p lean_transpiler` run from the root (observed; the cause was not investigated).

**N02, closed** (D20-M5 left it open: the fresh programs' tuples were chosen by the bridge's own author):
- Codex B 0236 wrote five fresh M5 programs, with independent expected rows (OUTPUT `dd75672c…`).
- Claude C 0120 captured them with fresh custody and ran them through the committed M5 (OUTPUT `407380c5…`): the four admitted roots agree
  with Lean's `#eval`, Lean's `#reduce` and B's expected values on all 33 inputs in both configurations, including `depth32Swap` at the exact
  depth edge; every receipt's depth and bytes equal B's predictions; `maskedOverflow` is refused (`Range`) before link.

**Erratum E-D20M5-1** (to D20-M5, item 2): "The depth limit is shared with M1–M4 through the unchanged parser" is overbroad. Codex B 0237's caps
account found it (OUTPUT `91754650…`), and the committed sources confirm:
- M5's target-depth cap of 32 (`TARGET_DEPTH`) is the nesting limit of the shared target parser `m2::parse` in `m2.rs`, which `m2b.rs` also
  imports;
- `m2c.rs`, `m3.rs` and `m6.rs` parse targets with their own local copies, also capped at 32;
- `m4.rs`'s local parser allows 48;
- `m1.rs` has its own checker with an inline target parser for its bounded successor grammar; it does not use `m2::parse`.
- **Unchanged:** M5's caps, 32 and 8,192 B, and everything else D20-M5 records.

**The evidence** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| The N03 note | Codex F 0138, SOUND WITH NOTES | `7cd69aa2…` |
| R0 patch | Codex F 0140 | `9f0d2bf4…` |
| R0 review | Codex H 0048, REVISIONS REQUIRED (H48-F01) | `d3b4a536…` |
| **R1 patch and author runs** | Codex F 0142: F's 2 changed selections per configuration | `fa5694c9…` |
| **R1 re-check** | Codex H 0050, CLOSED WITH NOTES | `d01f240f…` |
| R1 replay on `69c3e9f` | Claude C 0122, MEASURED-GREEN, 389 rows | `f35c51d6…` |
| **R1 replay on `b242ac5`** (this commit's image) | Claude C 0123, MEASURED-GREEN, 411 rows | `1fd3a2e1…` |
| N02's programs | Codex B 0236 | `dd75672c…` |
| N02's measurement | Claude C 0120, N02 CLOSED | `407380c5…` |
| The erratum's source | Codex B 0237 | `91754650…` |

- **On this commit's exact image:** all 44 `lean_pair_bridge` tests, M6's 11 and the M1–M4, M2-x and J-1 sets, 154 rows per configuration, plus the
  `lean_transpiler` suite once; no new warning against unchanged-base twins.

**Authority:**
- the standing delegation `4279ea86…`;
- the owner's general-compiler-work direction `1badc4c8…`;
- the D20-M5 record and its decisions, unchanged.

**Exact bindings** (SHA-256):

| Item | SHA-256 |
| --- | --- |
| `N03_WORK_BOUND.patch` (R1) | `ddab5aa33bd6c5cba5e2213242e71031c93454243fde64afde4618c4f4f00a6a` |
| Codex F 0142 `POSTIMAGE_BINDINGS.json` | `6c0d6caa98bd54bb813b6ce3d5594a8bbe6ec701f29db396904c6115feb301c7` |
| Codex F 0142 OUTPUT_BINDINGS | `fa5694c9a29448cbbb229a1f8868ef741bd94a02aaa4642fae8d0f7c894109ab` |
| Codex H 0050 OUTPUT_BINDINGS | `d01f240fad3a64fae0cd78687682fcc08b0005a8da66e9fba0bda8ac413518a9` |
| Claude C 0123 OUTPUT_BINDINGS | `1fd3a2e1f356ae20aac3d3b1ce4a1675b6bc43f395ca934579bd8a8ba1b4c2f9` |
| Claude C 0120 OUTPUT_BINDINGS | `407380c5d27ba3ee0d4337e2174885d3fc4d21779be6821feb06db4a678eadd6` |

**Non-claims:** a PARTIAL intermediate milestone under the owner's two-tier bar. Qualified domains **NONE**.
- The work bound covers arithmetic entrances and clones during admission, not all import, canonicalization, allocation or CPU work.
- No guarantee of thread-local destruction order, and no reproduction of an uncaught abort.
- No capacity, protection or memory-safety claim.
- Prepared-S2 and native stay HELD.
- No phase completion and no official demonstration.

## D20-GQ1 — the AΣ October 26 vertical slice: generated query programs, checked evidence and a receiver, on the evidence route

SOURCE — This commit (Claude B's slice commit) records `GQ_SLICE_INTEGRATION_R3.patch` `2084e614…` (Codex F 0146, OUTPUT `ba5c6b9d…`) on `7e06cb1`. Its 19 paths:
- **modified,** append-only: `src/compiler/private_p0_s1/tests.rs` (one test-module mount);
- **added:** the test-only receiver, `src/compiler/private_p0_s1/tests/gq_vertical_slice_receiver.rs` and six submodules under
  `src/compiler/private_p0_s1/tests/gq_vertical_slice_receiver/` (`integration.rs`, `integration/adversarial.rs`, `integration/association.rs`,
  `integration/canonical.rs`, `template.rs` and `wire.rs`), and 11 fixtures under its `fixtures/` folder.
- No production compiler path changes. M1–M6, N03, every manifest and `Cargo.lock` are unchanged.
- **Twelve of the fifteen receiver tests require runtime folders,** so they carry
  `#[ignore = "needs GQ_INPUT_DIR and GQ_RECEIVER_DIR: the sealed October 26 slice inputs"]`. They run with `--ignored` and both folders set,
  as the patch's README describes. Nine consume `GQ_INPUT_DIR`; the three legacy panel tests use compiled fixtures and
  require only `GQ_RECEIVER_DIR`. The other three tests run in the default suite.

**What AΣ is:** for a grammar-compressed program of integer updates, a declared model and an observer:
- **the constructor** (Codex G) derives each node's summary from the model and the observer;
- **the emitter** (G) generates a GQ-L1 query program for Loom (one bounded continuation loop over five I64 state leaves) and its constants;
- **Lean** (Claude E) checks the table and proves the request's Q0 result;
- **the receiver** checks the request, canonical source, associations, evidence, physical domain and link funding before link;
  linked-program accounting, execution and cleanup checks follow.
- **The contracts are Q0 R2** (Codex A 0319, CLOSED by Codex B 0241), under Claude A's O1–O6 decision `321896d8…`.

**What the slice does** (each check is before link unless noted):
1. **It takes the emitter's exact output** (G R1) for seven requests: the worked and g16 grammars in the checked I64, wrapping I64 and lower-only
   models, and the worked grammar in the upper-only model.
2. **It re-renders the complete canonical source** from the validated request and the certified table, and requires byte equality with the buffer
   it compiles.
3. **It checks the association sidecars** against Q0 R2's ProfileId `831b119e…` and InterpretationId `a98c8a3c…`, and the implementation
   association. Old or other associations are refused.
4. **It requires exactly one accepted entry in E's evidence manifest v2,** matching the request, constants, source and target.
5. **One-sided models:** it admits a start only under E's static realization premise. Otherwise it refuses with UnsupportedDomain, kept
   distinct from a modeled failure.
6. **Funding:** before link, it checks link funding against the source-analysis quote. After link, it reconstructs the conservative
   interpreter-tick bound from the actual linked program, and checks initialization, entry and batch funding at their boundaries.
7. **It runs the program in Loom,** decodes the Q0 triple with the receiver-owned original K, and publishes only after cleanup.

**The evidence:**
- **The frozen panel:** Codex H's baseline rows for the seven requests, 2,535 rows.
  - **2,417 admitted rows** equal both H's expected triples and Codex B's reference oracle.
  - **118 UnsupportedDomain refusals,** all before link.
  - Claude C 0124 reproduced this independently, with its own oracle adapter, with 0 mismatches.
- **The 268 original invocations** match too.
- **H's mutation suite:** all 90 mutants are refused before link (78 at CanonicalSource, 12 at Constants).
  - 78 DETECTED, 12 INCONCLUSIVE and 0 survivors.
  - The 12 are the g64 mutants: their base program had no evidence entry when the suite ran.
- **The controls:**
  - Codex C's hostile canonical sources are refused before link.
  - The association, decoder, status-injection, funding and terminal controls each publish no observation.

**QC-06, the emitted program against the proved descent** (Claude A's decision `3efb0c45…`, addendum 1 `134a3b66…` and erratum 1
`7c2c9ab9…`):
- **For the four worked programs** (`worked_checked-i64`, `worked_wrapping-i64`, `worked_lower-only` and `worked_upper-only`, G R1's exact bytes):
  - Claude E's 0082 and 0083 prove in Lean that the canonical template's fragment semantics returns the request's Q0 result for every admitted
    start and every K ≤ 7.
  - They also prove that G's bytes equal the Lean rendering.
  - Codex B 0247 and 0248 confirmed that meaning, with notes.
  - **The claim holds only on its trusted base:** that the Loom front end, lowering, ABI, interpreter primitives and the receiver's custody
    behave as specified for these sources.
- **For every other emitted program, QC-06 is OPEN.** The claim is finite: the exact generated sources produced the same complete results as the
  independent oracles on the listed invocations.

**The evidence table** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| Contracts | Codex A 0319, Q0 R2; Codex B 0241, CLOSED | `a348d4be…`, `6e8a2ac0…` |
| Constructor | Codex G 0018; Codex D 0263, SOUND WITH NOTES | `93a25948…`, `643e513e…` |
| Emitter | Codex G 0019; Codex C 0319, REVISIONS REQUIRED; G 0021 (R1); Codex B 0243, CLOSED WITH NOTES | `e9510b89…`, `f703e1e0…`, `3b9740f4…`, `4bedc02e…` |
| Lean slice certificate | Claude E 0079; Codex H 0051, CONFIRMED WITH NOTES | `e100a2ce…`, `ac67c532…` |
| Generic checker | Claude E 0080; Codex D 0267, REVISIONS REQUIRED (claim wording, closed by D 0268) | `be95449f…`, `b7648f5e…` |
| Manifest v2 and D266 fix | Claude E 0081; Codex D 0268, CLOSED WITH NOTES | `7fe3ba82…`, `86378765…` |
| QC-06 template | Claude E 0082; Codex B 0247, CONFIRMED WITH NOTES | `5b5c706c…`, `bf299fc9…` |
| QC-06 slice subjects | Claude E 0083; Codex B 0248, CONFIRMED WITH NOTES | `174b9be9…`, `098c5c49…` |
| Independent expectations | Codex B 0238 (reference oracle); Codex H 0052 (non-author set); Codex B 0244, AGREE WITH NOTES | `9f060e0c…`, `19476ebb…`, `4c65240c…` |
| Mutation suite | Codex H 0053 | `7c3a29d3…` |
| Receiver R0 | Codex F 0143; Codex A 0320, SOUND WITH NOTES | `83f77b67…`, `e51d6465…` |
| Receiver R1 | Codex F 0144; Codex C 0322, REVISIONS REQUIRED; Codex B 0245, SOUND WITH NOTES | `ec7a03fc…`, `36b1ec4c…`, `3308cd34…` |
| Receiver R2 | Codex F 0145; Codex C 0323, CLOSED WITH NOTES; Codex B 0246, SOUND WITH NOTES | `8336ef97…`, `cf5f46b2…`, `60c99ea2…` |
| Independent replay of R2 | Claude C 0124, MEASURED-GREEN, 441 rows | `845ff6db…` |
| **Receiver R3** (the `#[ignore]` gate, attribute-only) | Codex F 0146; Codex B 0249, CLOSED | `ba5c6b9d…`, `34693f24…` |
| **Independent replay of R3** (this commit's image) | Claude C 0125, MEASURED-GREEN, 471 rows | `22dc28d1…` |

**Authority:**
- the standing delegation `4279ea86…`;
- the owner's direction to begin the plan path `661a626c…`;
- the owner's QC-06 message (transcript line 109058, `3965b851…`) and the overnight permission `bdfe33d0…`;
- Claude A decisions `321896d8…` (Q0 O1–O6) and `3efb0c45…` (QC-06), with addendum 1 and erratum 1.

**Exact bindings** (SHA-256):

| Item | SHA-256 |
| --- | --- |
| `GQ_SLICE_INTEGRATION_R3.patch` | `2084e6149fa67e1b2c3ccd19379fcc9213ab0d8becec801511c89a0b1302a93b` |
| Codex F 0146 `POSTIMAGE_BINDINGS.json` | `33e8cc439ae50fb40a619438f9d0889bbbb9fe574b0b20f955deb1ee06dab00f` |
| Codex F 0146 OUTPUT_BINDINGS | `ba5c6b9db98f9a231eb9c0980beded58bdbdf91c68908b27ed163d40e0fc7275` |
| Codex B 0249 OUTPUT_BINDINGS | `34693f241e711beba85a7704e692d723bd3ecd86e2228b756a0b044fd6f50d7c` |
| Claude C 0125 OUTPUT_BINDINGS | `22dc28d1b7659d57ef6cc62b4751b3677424d6a5f5125c4b65bed10f489cde9f` |
| Claude A decision (QC-06) | `3efb0c45f6589f20e52656553ff2e2f2bf0455b5ce962d6e2f140361795ffc79` |

**Non-claims:** a PARTIAL intermediate milestone under the owner's two-tier bar. Qualified domains **NONE**.
- This is an evidence-route slice pass under addendum 1. It is not a pass of the proof-bound gate wording in the unreviewed web plan.
- No universal correctness claim for generated programs. QC-06 is OPEN except for the four worked programs, and those claims rest on the trusted
  base named above.
- **What is covered:** the seven programs use one observer, the prefix-parameter product of final value and first failure. It is the only one
  E's checker interprets, so other observers and scopes have no evidence path yet. Inc-only acyclic targets are refused as unsupported.
- **The one-sided domain is conservative:** it can refuse starts that would not overflow.
- **The account covers conservative interpreter ticks only.** Codex B's reviews name the omitted costs: preparation, host memory, transfer
  scratch, observation, the receiver's rendering, association and context work, and cleanup.
- The non-author development set has not yet run through the receiver.
- No capacity, protection or memory-safety claim. Prepared-S2 and native stay HELD.
- No registration, Ready capability, phase completion or official demonstration.

## D20-GQ2 — the receiver's general evidence path (R5): the non-author development set runs through the slice receiver

SOURCE — This commit (Claude B's R5 commit) records `GQ_RECEIVER_GENERAL_EVIDENCE_R5_DELTA.patch` `8aa9e13b…` (Codex F 0148, OUTPUT `f151300b…`) on
`e3f7799`, the D20-GQ1 slice. Its 9 paths, all test-only, under `src/compiler/private_p0_s1/tests/gq_vertical_slice_receiver/`:
- **modified,** append-only: `integration.rs` (two module mounts);
- **added:** `integration/devset.rs` and `integration/devset_binding.json`, Codex F 0147's compatibility run of the R3 path (OUTPUT `21dcfa02…`), and
  R5 itself: `integration/general.rs` and `integration/general/` (`input_binding.json`, `literal.rs`, `panel.rs`, `registry.json` and `runtime.rs`).
- No production compiler path changes. R3's test bodies, trust pins and predicates are byte-identical; `Cargo.lock` is unchanged.
- **Both new tests need the sealed inputs,** so each carries its own `#[ignore = "…"]` reason naming its input folders. The default suite shows
  R3's 3 passing tests and 14 ignored.

**Why R5 exists:** D20-GQ1's receiver is pinned to the slice: it accepts only the slice's grammar forms, one fixed manifest and revision 1's
theorem text. Codex F 0147 ran Codex H's non-author development set through it, and nothing linked. R5 is a separate, additive acceptance path.
R3's path is unchanged.

**What R5 checks** (items 1–5 before link; item 6 includes post-link accounting and execution):
1. **The original grammar:** the whole Ref/Repeat DAG, through the strict original parser, including retained lengths below a zero Repeat.
2. **The normalized table:** every summary is recomputed independently, and every retained original-map equation is checked, also when the
   emitter interns equal declarations. Only the entry's named checker revision's unit rules are admitted. Repeat uses the structural power
   recurrence, never a summary coincidence.
3. **The constants:** reconstructed from the checked table, and required byte-equal to the supplied canonical bytes.
4. **The evidence:**
   - it accepts registered manifest formats v4 and v5, and checker revisions 1 and 2;
   - it checks each entry's own pins (request, grammar, model, observer, constants, source, emission and association, target and instance
     module);
   - it requires the exact checker hash, function and accepted theorem line for the named revision;
   - it reads the Lean literals for the request and constants and joins them to the actual bytes;
   - it closes the proof receipt with the registered runs.
   There is no single fixed manifest digest. The registry is a finite test registry, not a production registration.
5. **The barriers:** nine controls refuse before link at their intended boundaries (source, constants, module, revision and accepted line, run,
   format, target, and an altered proof literal with coherent hash updates).
6. **The runtime:** eligible contexts are built once and moved into batches sized from the actual source and LIR costs under the unchanged 5M
   cap. Each batch gets a fresh interpreter. The actual-LIR bound gains one extension, zero loops for an acyclic root.

**The constants diagnosis** (F 0148, with Codex C 0327's correction): F 0147's Constants refusals came from 280 requests (6,588 rows).
- In 264, the emitter interns equal declarations, so the original map is not injective.
- In 112, the observer-selected schema omits fields: 98 omit `n`/`H` and 28 omit `dq`, with 14 in both.
- R5 independently checks the normalized witness and constants for its supported observer. The 112 schema-reduced requests remain
  parse-refused (98 parse/scope, 14 parse/observer); R5 does not add support for those observer-selected schemas.

**The evidence on the non-author set** (872 requests, 19,640 rows: Codex H's 20 grammars, Codex D's emission, both oracles):
- **80 admitted requests, 4,440 invocations:**
  - **3,194 executed,** and every one matches H's expectation and both of Codex B's engines on the full triple and observation: 0 mismatches;
  - **1,210 refused as UnsupportedDomain** under the conservative one-sided premise: 444 starts outside I64 and 766 whole-word range failures;
  - **36 held at link:** grammar h04's Empty root returns x with no operation that fixes its type, so the compiler cannot derive a signature. They
    are typed Infrastructure holds; no interpreter is initialized.
- **792 requests refused at parse** (6,320 scope rows and 8,880 observer rows), matching Claude E's kernel classification exactly.
- **g64:** all 429 baseline rows match, and all 12 g64 mutants are now DETECTED before link (11 at CanonicalSource, 1 at Constants). In D20-GQ1
  they were INCONCLUSIVE.
- **Independent replay:** Claude C 0126 reproduced it on `e3f7799` plus the nine-path R5 patch, before this record append, in both
  configurations (see the table).
  - Every decisive record equals F's; no new warning.
  - R3's 15 tests and the regression sets pass.
  - R4's compatibility test was checked only in the default mode (ignored with its reason); it was not run with its inputs.

**`check2`, the checker revision behind 20 of the admissions:** Claude E's 0085 adds Concat unit elimination. Codex D 0270 found no theorem defect.
The two prose findings were corrected in E's 0087 and 0089 and re-checked by D (0271 and 0273).

**What is not covered:**
- **h04:** the Empty-root identity source is not typed; any repair is a separate source and semantics choice.
- **The 792 parse refusals** are unsupported observer scopes (Whole, PrefixLiteral) and bodies (any-failure or first-failure alone). The checker
  interprets one observer. They are not wrong answers, and say nothing about those emitted programs either way.
- **The one-sided domain is conservative:** it can refuse starts that would not overflow.
- **The account** (Codex B 0251, SOUND WITH NOTES):
  - the 5M cap precedes interpreter construction, not every host allocation;
  - admission validation is outside the metered ticks;
  - Empty and Inc roots have no positive zero-loop receipt;
  - loading is eager.
- **This is not the decisive non-author run.** That is Claude C's run under Codex H's pre-registered protocol R1 (ProtocolId `faa89739…`,
  OUTPUT `89310f2c…`; reviewed by Codex D 0272 and 0274), on this committed machinery, once its machinery lock is filled.

**The evidence table** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| Non-author set and expectations | Codex H 0052; Codex B 0244, AGREE WITH NOTES (19,640 rows) | `19476ebb…`, `4c65240c…` |
| Mutation suite | Codex H 0053 | `7c3a29d3…` |
| Emission of the set | Codex D 0269 (G's emitter, unchanged) | `9747e1aa…` |
| Checker on the set, g64 | Claude E 0084 | `8467b179…` |
| Checker revision 2 | Claude E 0085 | `8138acec…` |
| Manifest v5 | Claude E 0086, with erratum E86-1 | `160f1e7a…`, `f1e77471…` |
| `check2` meaning | Codex D 0270, REVISIONS REQUIRED (prose only) | `c4172867…` |
| `check2` prose | Claude E 0087 and 0089; Codex D 0271 | `5e7299bd…`, `73e0ee5b…`, `3c491861…` |
| `check2` prose closure | Codex D 0273 | `2ff3ea00…` |
| Receiver R4 (the R3-path run) | Codex F 0147, PARTIAL (nothing linked) | `21dcfa02…` |
| **Receiver R5** | Codex F 0148, PARTIAL author evidence | `f151300b…` |
| R5 source | Codex C 0327, CLOSED WITH NOTES | `c7fce5be…` |
| R5 account | Codex B 0251, SOUND WITH NOTES | `98106745…` |
| **Independent replay of R5** (`e3f7799` plus the nine-path patch, before this record append) | Claude C 0126, MEASURED-GREEN, 477 rows | `50358034…` |
| Run protocol (for the decisive run) | Codex H 0055 and its R1 (0057); Codex D 0272, REVISIONS REQUIRED (one field), and 0274, CLOSED WITH NOTES | `b3f1a201…`, `89310f2c…`, `c97a9b9c…`, `57fba5d4…` |

**Authority:**
- the standing delegation `4279ea86…`;
- the owner's direction to begin the plan path `661a626c…`;
- the overnight permission `bdfe33d0…`;
- Claude A's QC-06 decision `3efb0c45…`, with addendum 1 `134a3b66…`.

**Exact bindings** (SHA-256):

| Item | SHA-256 |
| --- | --- |
| `GQ_RECEIVER_GENERAL_EVIDENCE_R5_DELTA.patch` | `8aa9e13b0b09d75946812d1a9b86e922a347bf3ab38a92a25a91dd36c07dfaf7` |
| Codex F 0148 `POSTIMAGE_BINDINGS.json` | `8c6469ba8eb9fc3de99e498613e5a302dbb04b5f7eafe2f91b4a83fe9933007d` |
| Codex F 0148 OUTPUT_BINDINGS | `f151300b6aa300b80907f0804d54ddfb92d4b171e2dfc160380854a05899cc9d` |
| Codex C 0327 OUTPUT_BINDINGS | `c7fce5bec112dda90988f8e95555c5972f565b13973f96b6f982a0a8ca8c4efc` |
| Codex B 0251 OUTPUT_BINDINGS | `981067458407ffd1a5b8780ba765e93c00d142b60beb025ad048d49dd4507921` |
| Claude C 0126 OUTPUT_BINDINGS | `503580342429c477e39605c541bf01fff66e763d5c62f31650fd2540e4dc61f8` |

**Non-claims:** a PARTIAL intermediate milestone under the owner's two-tier bar. Qualified domains **NONE**.
- No universal correctness claim for generated programs. QC-06 stays OPEN except for D20-GQ1's four worked programs, on their trusted base.
- No claim that the non-author item of November 2 is met: that needs the decisive protocol run.
- No capacity, protection or memory-safety claim. Prepared-S2 and native stay HELD.
- No registration, Ready capability, phase completion or official demonstration.

## D20-GQ3 — two act-one amendments to the general receiver path: R6 registers act two's E2 evidence run; R7 refuses acyclic (Empty/Inc) roots before link

SOURCE — This commit (Claude B's R6+R7 commit) records Codex F's two test-only deltas on `099bb91`, the D20-GQ2 receiver:
- **R6:** `GQ_RECEIVER_R6_E2_REGISTRATION_DELTA.patch` `4217bee6…` (Codex F 0149, OUTPUT `cab64519…`);
- **R7:** `GQ_RECEIVER_R7_ACYCLIC_EXCLUSION_DELTA.patch` `ba12b3c6…` (Codex F 0150, OUTPUT `1f4f48ea…`), applied on R6.
- **Their 6 paths,** all under `src/compiler/private_p0_s1/tests/gq_vertical_slice_receiver/integration/`:
  - modified: `general.rs`, `general/registry.json` and `general/panel.rs` (append-only);
  - added: `general/registration.rs`, `general/registration_binding.json` and `general/panel/acyclic.rs`.
- No production compiler path changes. Existing R3/R5 test function bodies and pins are byte-identical; R7 adds the
  normalized-root source-route exclusion to the general admission predicate. All other predicate bytes and `Cargo.lock` are unchanged.
- **Both new tests need their sealed inputs,** so each carries its own `#[ignore = "…"]` reason. The default suite shows R3's 3 passing tests and 16
  ignored.

**R6, the registration of act two's E2 run** (Codex C's C327-N02 and C328-N01 asked for an act-one amendment):
- Claude E's E2 kernel-checked 40 table-patch certificates and their fresh acceptances under `check2` (OUTPUT `d9f2b61f…`). Its run was not in R5's
  receiver-owned registry, so R5 could not admit those entries.
- R6 adds that one run, `b6c8ee47…`, to `general/registry.json`, exactly as E2 proposed. The three old runs and every other registry field are
  unchanged, and R5's submission predicates are unchanged.
- **Its test** admits all 40 fresh E2 entries before link, keeps the 3 originals on revision 1, rechecks the 80 earlier certificates, and refuses
  8 controls at their boundaries: wrong revision, wrong provider manifest, unregistered run, two swapped bundles, a stale request, a changed
  source and a duplicate registry key.
- It performs prelink admission checks, including x=0, K=N canaries, and executes no fresh query. Live consumption is act two's F1.

**R7, the frozen Empty/Inc acyclic-template exclusion before link:**
- **Why:** Codex H fixed the protocol without opening F0148 or later set-run outputs. Earlier slice/prelink evidence and oracle
  predictions were permitted; this is not blindness to every earlier run or a certification of external chronology. It expects h04's
  four Empty-root requests (40 rows) to refuse before link as `REFUSE_ACYCLIC`. D20-GQ2 recorded 36 link-hold rows as Infrastructure
  and 4 domain refusals; Infrastructure is the report's fallback code for those link errors.
  - Claude A chose to make the machinery do what was pre-registered. No protocol expectation changed.
- **The predicate** is exactly "the normalized root is `Node::Empty` or `Node::Inc(_)`", in the closed three-variant node enum. A Concat root,
  even of zero expanded length, is not excluded.
  - It runs after the request, revision, normalization, constants and canonical-source checks, and before target association, evidence,
    invocation/domain validation, source-account/link-funding checks and link. The test callers construct `Funding::ample(1)` before prelink.
  - It uses the slice's existing raw code, `UnsupportedAcyclicDiagnostic`.
- **The effect:** all 40 h04 rows now refuse at that boundary, with zero links, interpreters, initializations or invocations. Every other row's
  outcome is unchanged.

**The evidence:**
- **The reviews:**
  - R6's source and receipts: Codex C 0330, CLOSED WITH NOTES. The fourth run is qualified exhaustively: 43 eligible pairs, 81 sources,
    130 steps.
  - R6's account: Codex B 0254, SOUND WITH NOTES.
  - R7's source: Codex C 0331, CLOSED WITH NOTES. The predicate and its placement are as stated, and the raw-to-family mapping is supported as an
    input to the machinery lock.
  - R7's account: Codex B 0255, SOUND WITH NOTES.
- **Independent replay:** Claude C 0127 measured `099bb91` + R6 + R7's six paths, in both configurations.
  - **The totals:** 485 rows: 453 PASS and 32 expected IGNORED, with 0 failures.
  - **The non-author set:** 3,194 executions match H and both of B's engines; 1,206 UnsupportedDomain; 40 UnsupportedAcyclicDiagnostic; 792
    requests refused at parse (15,200 rows).
  - **The 40 changed rows** are exactly the 36 old link holds and 4 old domain refusals. The other 19,600 rows equal its D20-GQ2 replay records,
    apart from R7's new stage receipt.
  - **R6:** its admissions, certificates and controls are as stated.
  - **The rest:** g64's 429 baselines and 12 legacy mutant comparisons are unchanged; R3's 15 tests and the regression sets pass;
    there is no new warning. The compared decisive fields agree with F's; R6 traces agree after removing R7's added source-route PASS receipt.

**Not covered:**
- **This is not the decisive non-author run (N05).** That runs under H's protocol R1 (ProtocolId `faa89739…`, reviewed by Codex D 0272 and 0274) on
  committed machinery, with an independently filled machinery lock, including H57-LOCK-H04.
- **The R7 mapping** to `UNSUPPORTED_TEMPLATE_ACYCLIC` is a supported lock input, not the lock.
- **Codex C's C331-N02:** the legacy g64 mutation labels are not H's. Four are `EQUIVALENT_CONTROL_PASS` in H's protocol, and H fixes the no-witness
  challenge at x=0, K=1. N05 must use H's.
- **The Empty-root source** is still not typed by the compiler; R7 refuses it before it reaches the compiler.
- **Not run:** fresh E2 query execution, and R4's compatibility test in the configured mode.
- **The account:** unchanged Concat interpreter-tick quotes/funding retain D20-GQ2's assumptions and limits. B0254 adds the larger
  registry, duplicate preparation gate and extra frozen-input/submission retention; B0255 adds one trace record (not a proven single
  allocator call) and the new test's extra normalization work. These host costs remain outside ticks, with no general host byte/time cap.
  R7 excludes Empty/Inc before runtime; it does not repair or positively qualify the old leaf/zero-loop execution path.
- **The proof receipts:** E2's actual `.olean` binaries are not retained. C329/C330's source/recorded-receipt review and the native receiver
  replay do not supply an independent E2 kernel/axiom replay; that remains separate. C329-N01's unused `zero_split` metadata note remains.

**The evidence table** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| E2 evidence, the registered run's provider | Claude E 0091; Codex C 0329 (RE), SOUND WITH NOTES | `d9f2b61f…`, `cd5881be…` |
| The act-one amendment requirement | Codex C 0327 (C327-N02) and 0328 (C328-N01) | `c7fce5be…`, `7d4c231f…` |
| **R6** | Codex F 0149, PARTIAL author evidence | `cab64519…` |
| R6 source and receipts | Codex C 0330, CLOSED WITH NOTES | `8289e0bc…` |
| R6 account | Codex B 0254, SOUND WITH NOTES | `7517fbff…` |
| **R7** | Codex F 0150, PARTIAL author evidence | `1f4f48ea…` |
| R7 source | Codex C 0331, CLOSED WITH NOTES | `afe075d7…` |
| R7 account | Codex B 0255, SOUND WITH NOTES | `62105e84…` |
| **Independent replay of R6 + R7** (`099bb91` + the six paths) | Claude C 0127, MEASURED-GREEN, 485 rows | `336f3443…` |
| The protocol R7 implements | Codex H 0055 and its R1 (0057); Codex D 0272 and 0274 | `b3f1a201…`, `89310f2c…`, `c97a9b9c…`, `57fba5d4…` |

**Authority:**
- the standing delegation `4279ea86…`;
- the overnight permission `bdfe33d0…`.

**Exact bindings** (SHA-256):

| Item | SHA-256 |
| --- | --- |
| `GQ_RECEIVER_R6_E2_REGISTRATION_DELTA.patch` | `4217bee6b9deb2d7f751a6f245a40737e59b1ea6bed6c44e8eb5f661b8ab56ba` |
| `GQ_RECEIVER_R7_ACYCLIC_EXCLUSION_DELTA.patch` | `ba12b3c6a36be7897680f8330a8e89b01e9dbf1e06b461cd447eacc9f1816052` |
| Codex F 0149 OUTPUT_BINDINGS | `cab6451943f88ae1cb270a87b3d7ad2261ee5fd9b81577186b3d89fd904b4b1c` |
| Codex F 0150 OUTPUT_BINDINGS | `1f4f48ea0d847ad60641d730831bcd35d83c75caf4298f23eb406a361325eb94` |
| Claude C 0127 OUTPUT_BINDINGS | `336f34439bd972bd76e68c9018561d13da76ed4db8293929a8afb5769104432c` |
| Claude C 0127 `IMAGE_INVENTORY.json` | `a59ba2909dad83bab34aa0177afda1bc274b1ab9f0e9dbd93653e8b0149ccbe7` |

**Non-claims:** a PARTIAL intermediate milestone under the owner's two-tier bar. Qualified domains **NONE**.
- No universal correctness claim for generated programs. QC-06 stays OPEN except for D20-GQ1's four worked programs, on their trusted base.
- No claim that the non-author item of November 2 is met: that needs N05.
- No acyclic-template execution is authorized, and no repair chain is accepted.
- No capacity, protection or memory-safety claim. Prepared-S2 and native stay HELD.
- No production registration, Ready capability, phase completion or official demonstration.

## D20-GQ4 — act one's N05 protocol harness (R8 through R4): Codex H's pre-registered non-author run as a test-only harness on the general receiver path

SOURCE — This commit (Claude B's R8 commit) records Codex F's test-only harness chain on `67fbbb2`, the D20-GQ3 receiver. Each delta applies on the one before it:
- **R8:** `GQ_N05_PROTOCOL_HARNESS_DELTA.patch` `9a2624e6…` (Codex F 0151, OUTPUT `ef5f65bb…`);
- **R1:** `GQ_N05_PROTOCOL_HARNESS_R1_DELTA.patch` `5edc20f5…` (Codex F 0153, OUTPUT `0236a76c…`);
- **R2:** `GQ_N05_PROTOCOL_HARNESS_R2_DELTA.patch` `f2d8c94a…` (Codex F 0155, OUTPUT `43b67e48…`);
- **R3:** `GQ_N05_PROTOCOL_HARNESS_R3_DELTA.patch` `22d3561d…` (Codex F 0157, OUTPUT `068b1cfa…`);
- **R4:** `GQ_N05_PROTOCOL_HARNESS_R4_DELTA.patch` `aac8b6ac…` (Codex F 0158, OUTPUT `810102fe…`).
- **Its 5 paths:**
  - modified: `src/compiler/private_p0_s1/tests/gq_vertical_slice_receiver/integration/general/panel.rs`, append-only (R8's module line);
  - added, under `src/compiler/private_p0_s1/tests/gq_vertical_slice_receiver/integration/general/panel/`: `n05.rs`, `n05_binding.json` and `n05_mapping.json`;
  - added: `tools/codex/gq_n05.py`, the in-image adapter that the test calls to compute H's PASS_RULES.
- **Unchanged:** no production compiler path changes. The receiver, decoder and predicates, Codex H's frozen protocol files, expectations and
  mapping, and `Cargo.lock` are byte-identical. R3's, R5's, R6's and R7's tests and pins are unchanged.
- **The decision document:** the author images carried an older copy of this document. That difference is not taken; HEAD's document stays, plus
  this section.
- **The new test needs its sealed inputs,** so it carries an `#[ignore = "…"]` reason. The default suite shows R3's 3 passing tests and 17 ignored.

**What the harness does** (H's protocol R1, ProtocolId `faa89739…`):
- **Its rows:** all 872 non-author requests and 19,640 invocation rows per configuration, plus 2,964 baselines, 90 mutations and 4 decoder controls,
  in frozen serial order.
- **Batching:**
  - It runs bounded batches: prelink per row, link per group, and validation, initialization and closing per batch.
  - A refusal flushes the admitted span before the refusal is recorded.
  - Publication is atomic.
- **Its finalizer** binds each row to its own receiver trace: the exact stdout window, the batch, the context and the Report.
- **What each revision fixed:**
  - **R1:** exact-integer capture.
  - **R2:** C332-R01, the frozen serial order, and C332-R02, each row's own status and lifecycle. Full row-stage closure finished in R4, under
    C335-R02.
  - **R3:** bounded batches and per-row traces.
  - **R4:** C335-R02, the stage ledger after a post-decode receipt failure. The startup-containment fix for C335-R01 and B0260-R01's launch fix are
    in F's external author runner (`RUNNER_R4_DELTA.patch`), which is not committed.

**The evidence:**
- **The reviews:**
  - **R8 and R1:** source, Codex C 0332, REVISIONS REQUIRED: C332-R01 and R02. Account, Codex B 0257, SOUND WITH NOTES.
  - **R3:** source, Codex C 0335, REVISIONS REQUIRED: C335-R01 and R02; it closed C332-R01. Account, Codex B 0260, REVISIONS REQUIRED: B0260-R01,
    a launch race in F's external runner.
  - **R4:** source, Codex D 0279, **CLOSED WITH NOTES**. It closes C335-R01 and R02, and B0260-R01's shared launch defect, at the source-review
    level.
  - **R4's account, Codex B 0261, REVISIONS REQUIRED,** with one finding, **B0261-R01**, in F's external runner only. Claude A's scope note
    (`claude-a-scope-2026-10-23-b0261-r01-external-runner.md`, `6371687b…`) records that it does not cover the committed paths. It stays
    OPEN for any use of that runner.
- **The author run:** R4's plain author selection PASS in 1,536.5 s.
  - 0 mismatches.
  - Of the 90 mutations, 70 are DETECTED and 20 are equivalent controls.
  - Its status is PARTIAL only for the missing lock and RUN_BINDING, and the second configuration.
- **Independent replay:** Claude C 0129 measured `67fbbb2` + these 5 paths (1,667 files, with HEAD's decision document), in both configurations,
  on Claude C's own runner. F's external runner was not used.
  - **The totals:** 78 rows: 44 PASS and 34 expected IGNORED, with 0 failures. There is no new warning: `check --lib` gave 174 = 174 and the test
    builds 70 = 70.
  - **R8's PASS_RULES verdict, per configuration** (plain and `loom_c4_m2_link`): configuration data **PASS**. The overall status is PARTIAL, only for
    the missing machinery lock and RUN_BINDING, plus the adapter's note that each configuration was captured in its own process. **0 mismatches.**
  - **Its counts,** equal in both configurations and to F R4's plain verdict:
    - 872 requests, 19,640 invocations, 2,964 baselines, 90 mutations (70 DETECTED, 20 EQUIVALENT_CONTROL_PASS), 4 decoder rows and 1,264 groups;
    - 3,194 main and 2,846 baseline executions;
    - g64's 429 baselines and 12 mutations;
    - 19 synthetic negatives rejected;
    - the batch trace PASS, with 149 batches and 6,041 row invocations.
  - **Preservation:** every R3, R5, R6 and R7 capture equals Claude C's 0127 run, 36 of 36.
  - **The commit image:** tree `d7fa512b…` on parent `67fbbb2`, before this record.

**Not covered:**
- **This is not N05.** N05 runs on this commit after Codex E's machinery lock, part 2. Claude C runs it, on Claude C's own runner, in both
  configurations.
- **Still open, and not in this commit:**
  - B0261-R01, in the external runner;
  - Codex C 0336's defensive admitted-source and x/K checks (the current callers are covered);
  - the middle-row decode-failure control.

  R8 R5 (Codex F 0161) addresses all three. Codex C 0338 is CLOSED WITH NOTES and Codex B 0264 SOUND WITH NOTES on it. Its native run and commit
  follow N05.
- **`general.rs:495-496`** maps every `InvocationContext::new` error to UnsupportedDomain (Codex C 0336). That label alone does not prove a
  mathematical domain violation.
- **Host costs:** the harness's trace windows, JSON, files and the finalizer's scans remain outside interpreter ticks. No host byte or time cap is
  claimed.
- **Not run:** R4's devset test in the configured mode, and all-targets and all-features builds.

**The evidence table** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| R8 | Codex F 0151 | `ef5f65bb…` |
| R8 R1 | Codex F 0153; Codex C 0332; Codex B 0257 | `0236a76c…`, `32ed2887…`, `3c5b1ebb…` |
| R8 R2 | Codex F 0155 | `43b67e48…` |
| R8 R3 | Codex F 0157; Codex C 0335; Codex B 0260 | `068b1cfa…`, `d5b3e8e1…`, `d577d823…` |
| **R8 R4** | Codex F 0158; Codex D 0279, CLOSED WITH NOTES; Codex B 0261 | `810102fe…`, `6a74d039…`, `87faedd3…` |
| **Independent replay** | Claude C 0129, MEASURED-GREEN, 78 rows | `28a8d404…` |
| The code-claim checks | Codex C 0336 | `5a41df96…` |
| R8 R5, not in this commit | Codex F 0161; Codex C 0338, CLOSED WITH NOTES; Codex B 0264, SOUND WITH NOTES | `5125a8c6…`, `ae127920…`, `fb05d481…` |
| The protocol | Codex H 0055 and its R1 (0057); Codex D 0272 and 0274 | `b3f1a201…`, `89310f2c…`, `c97a9b9c…`, `57fba5d4…` |

**Authority:**
- the standing delegation `4279ea86…`;
- the overnight permission `bdfe33d0…`;
- the owner's standing local-commit authorization.

**Exact bindings** (SHA-256):

| Item | SHA-256 |
| --- | --- |
| `GQ_N05_PROTOCOL_HARNESS_DELTA.patch` (R8) | `9a2624e6e2cfadbdf066a1482e55f89e60168ce38db8b4e2f4a35963fd62a4e8` |
| `GQ_N05_PROTOCOL_HARNESS_R1_DELTA.patch` | `5edc20f5b55a7af3184d3eee69ae3e991c435f96cc01e0c7bbcd40a4c4855ff8` |
| `GQ_N05_PROTOCOL_HARNESS_R2_DELTA.patch` | `f2d8c94acf5485bd7832eb2986ecf821d604a0d3624ce6ac99c5d9dc524baa49` |
| `GQ_N05_PROTOCOL_HARNESS_R3_DELTA.patch` | `22d3561d25db00d889c3fd937436b83fde12c84233c4324943fee2c7517539f4` |
| `GQ_N05_PROTOCOL_HARNESS_R4_DELTA.patch` | `aac8b6ac33f95a804e65edd16febded596234915a7db435729e3d34711c519cd` |
| Codex F 0158 OUTPUT_BINDINGS | `810102fe465735e68a962ae9a9bd9a38755255ce4e36b7e988ecd85c5de16040` |
| Claude C 0129 OUTPUT_BINDINGS | `28a8d4045bd061e2b0675b2b691c5e9606c8e309f19dd393b612f055c6a8b38f` |
| Claude C 0129 `IMAGE_INVENTORY.json` | `7b8d4894f9a97be0ad6eda60daf848ca613b9b3f52479c26542431dd9b4c3829` |

**Non-claims:** a PARTIAL intermediate milestone under the owner's two-tier bar. Qualified domains **NONE**.
- No N05 result.
- No universal correctness claim for generated programs. QC-06 stays OPEN except for D20-GQ1's four worked programs, on their trusted base.
- No claim that the non-author item of November 2 is met: that needs N05.
- No capacity, protection or memory-safety claim. Prepared-S2 and native stay HELD.
- No registration, Ready capability, phase completion or official demonstration.

## D20-GQ5 — N05, act one's decisive non-author run: PASS on the committed harness `78d8b7b` under a LOCKED machinery record, independently confirmed

SOURCE — This docs-only commit records N05. It changes no source path.

**What ran:**
- **The protocol:** Codex H's non-author run protocol R1 (ProtocolId `faa89739…`), prepared without opening or searching F0148 or later set-run outputs,
  with earlier permitted prelink and slice-run exposure disclosed. Codex D 0272 requested the decoder-field correction; 0274 returned CLOSED WITH NOTES on R1.
- **The machinery:** the committed harness `78d8b7b` (D20-GQ4), with Claude C's pre-lock custody executables, plain `72b32903…` and
  `loom_c4_m2_link` `a8482b3d…`. They were built with no test run and kept unchanged.
- **The lock:** filled by Codex E, with prior exposure disclosed and dispositioned. It is LOCKED: `MACHINERY_LOCK_CORE.json` `60a1a615…`, MachineryId `99d29a98…`, with an
  exact schema PASS and all 60 references resolved.
  - **Codex H's independent review:** CLOSED WITH NOTES, "E's exact lock may admit prospective N05 under card 0135 as it stands".
- **The run:** Claude C, under run card 0135, once per configuration, with no retry and no tuning. RunId `835b56d5…`.

**The result:**
- **`overall_status` PASS,** from C's combined finalization over both configurations, literally against PASS_RULES. Every item holds:
  - 1,744 requests and 39,280 invocation rows;
  - 6,388 development-set and 5,692 baseline executions;
  - 70 mutations DETECTED and 20 equivalent controls per configuration, and g64's 12 all conclusive;
  - 19 of 19 nonempty grammar panels complete, with h04's negative-only panel also covered, and h01's 168 executions per configuration;
  - zero mismatches, undeclared refusals, crashes, skipped rows and publications before cleanup and terminal.
- **Codex H's independent verification:** CONFIRMED WITH NOTES. It reproduces all 24 PASS_RULES items from the result tables against the frozen
  expectations, and every published value matches. It also verifies the identities and the chronology: lock, then run core, then first process.

**The narrow supported statement** (H 0070): "h01 passed the frozen supported-domain panel and its declared negative controls", within this full
finite-protocol result.

**Disclosed limits:**
- **No pristine blindness.** The lock lane correctly stopped three times under my then-current exposure rules and sealed PARTIAL with the encountered text.
  The lock preserves those disclosures verbatim. My decision and two addenda ultimately prohibited newly encountered results of the machinery being
  locked, with explicit exceptions for the permitted record classes and already-disclosed statements. Those include the remark that C0129, an earlier
  unlocked replay in author-dry-run mode, completed within its limits.
- **H70-N01:** C's statement that the outcome was computed once is not independently established. C reports that two earlier finalizer invocations
  stopped before the outcome; their script versions and contemporaneous failed-invocation transcripts were not retained. H confirms one retained
  completed finalization and independently reproduces the finite PASS.
- **Earlier dry runs matched,** and the team (not the lock lane) had seen them. N05's value is a locked, pre-registered, non-author execution of
  exactly the committed bytes. It is not a first look.

**The evidence table** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| The protocol | Codex H 0055 and R1 (0057); Codex D 0272 and 0274 | `b3f1a201…`, `89310f2c…`, `c97a9b9c…`, `57fba5d4…` |
| The committed harness | Claude B 0218 (`78d8b7b`) | `1e307e13…` |
| The pre-lock build and plan R2 | Claude C 0130 and 0133 | `11e3ce45…`, `c03ae445…` |
| The lock, part 1 | Codex E 0049 | `00133e02…` |
| The lock attempts that stopped | Codex E 0053, 0054 and 0055, each PARTIAL | `4a80e36e…`, `b35e25de…`, `6f09a76a…` |
| **The lock** | Codex E 0056, LOCKED | `9a4046b8…` |
| The lock's review set | Claude A | `6f670c18…` |
| **The lock's independent review** | Codex H 0068, CLOSED WITH NOTES | `b33572cd…` |
| **N05** | Claude C 0135, PASS | `ceaede81…` |
| **The independent verification** | Codex H 0070, CONFIRMED WITH NOTES | `c664ef6f…` |

**The decisions and authority:**
- the exposure disposition `834c464e…` and its addenda `9eb2f4dc…` and `0d380ffc…`;
- the dispatch record `701f614e…`;
- the standing delegation `4279ea86…`, and the overnight permission `bdfe33d0…`.

**Non-claims:**
- No universal correctness claim for generated programs. QC-06 stays OPEN except for D20-GQ1's four worked programs, on their trusted base.
- No acceptance, qualification, capacity, protection or memory-safety claim. Prepared-S2 and native stay HELD.
- No official demonstration and no phase completion.
- **What N05 covers after later commits:** each later commit gets an applicability record listing its changed files against N05's locked receiver
  closure and stating which selections were rerun on the final subject (decision `f5f2b1fc…`). N05's original result is never replaced.

## D20-GQ6 — R9, the registration of act one's evidence campaign (test-only): 41 kernel-checked entries from two provider runs admitted before link, with the applicability record against N05

SOURCE — This commit adds R9's five test-only paths and this section. No production compiler path changes.

**What R9 does:**
- **The registration:** Claude E's evidence campaign joins the receiver's registry as 41 entries in two provider runs: 39 from E3 (Claude E 0092) and
  2 from the supplement E3S (Claude E 0093), the mirrored positive-prefix lower-only and upper-only cases. Each entry is admitted before link, with
  distinct compile and kernel roles, its axiom-audit line and its recorded `.olean` hash joined. These role checks cover this finite approved set;
  they are not a generic validator for future registrations, and they compare recorded hashes, not the bytes the kernel consumed.
- **Exact preservation:** R6's `runs.len() == 4` is replaced. The expected registry is the approved historical base, pinned to HEAD's
  `registry.json` bytes (`92fbabd5…`, 110,126 B), plus exactly the approved additions, compared as a whole JSON value.
- **The 20 NOT CHECKED requests** (17 from E3, 3 from E3S) stay refused before link. They are operational non-completions under the memory guards,
  not refutations.
- **Scope:** evidence-stage admission only. Source account, domain, funding, link and runtime are NOT RUN for the 41 entries, as R9 states.

**The order and the supplement** (my decision `958c36c3…`, with addenda `95c63ad6…` and `7e807658…`):
- R9 lands before act two's RC Part 2 and W1, which superseded the earlier order. Act two composes on the HEAD current when it runs.
- The supplement's two kernel-checked entries are incorporated, which superseded the earlier narrowing of the mirrored case. The rehearsal counts
  61 candidates, 41 checked and 20 NOT CHECKED.
- Codex E's finite check of the rehearsal remap is CONSISTENT WITH NOTES, and addendum 2 adopts its qualified form. In particular, Gate 2 waits for
  the final source.

**The gates:**
- **The author package:** Codex F 0160, PARTIAL. Only formatting ran; the author never built it.
- **The source review:** Codex C 0337, CLOSED WITH NOTES.
- **The replay:** Claude C 0136, MEASURED-GREEN, on `78d8b7b` + R9 in both configurations. This was R9's first native run.
  - It compiles with 0 errors, and the warnings equal their twins (check 174 = 174, test builds 70 = 70).
  - All 80 rows meet their expectation (44 PASS, 36 IGNORED), and R9's new selection passes in both configurations.
  - Every preserved capture's GQ lines equal the sealed earlier run's (36/36). N05's capture was not rerun.
- **My registry check:** R9's approved base equals HEAD's `registry.json` as JSON, and R9's registry adds exactly the two runs, changing nothing else.
- **The evidence intake** (Claude E 0094, the rehearsal's CR00.E) matches the 41 entries. 29 are byte-equal, and the 12 panel entries match under
  addendum 1's join, with their construction fields equal to the accepted construction source (Codex G 0038, accepted by Codex B 0268). Its
  non-author review is pending. Until that review and CR01.P are accepted, R9's export does not count for rehearsal use.

**The applicability record** (Claude C 0136, `APPLICABILITY_R9.json` `a3598f8b…`):
- **The two N05-locked files R9 changes:** `general/registration.rs` (`893b73df…` → `84ae122c…`) and `general/registry.json` (`92fbabd5…` → `7863b038…`).
- **New paths, not in the lock:** `registration/e3.rs`, `registration_approved.json` and `registration_e3_binding.json`.
- **Rerun on the R9 tree:** the receiver module's default mode, plus the configured R3 15, R5, R6, R7 and R9 e3, in both configurations.
- **N05's PASS covers `78d8b7b` only.** The existing lock would refuse the R9 image. R9 keeps every prior registry value and appends two run records,
  so identical N05 row outcomes on the R9 tree are expected, but that is NOT MEASURED.

**The evidence table** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| The evidence runs | Claude E 0092 and 0093 | `e20f383b…`, `daeb1f5d…` |
| The author package | Codex F 0160, R9 | `714e292e…` |
| The source review | Codex C 0337, CLOSED WITH NOTES | `1aacb1f3…` |
| The construction source | Codex G 0038; Codex B 0268, CLOSED WITH NOTES | `543788db…`, `cf507ea3…` |
| The evidence intake | Claude E 0094 | `80bb8e1f…` |
| The remap check | Codex E 0057, CONSISTENT WITH NOTES | `189e3720…` |
| **The replay** | Claude C 0136, MEASURED-GREEN | `da9a3b3d…` |

**Non-claims:**
- A PARTIAL milestone, with qualified domains NONE.
- No transfer of N05's result to this tree, and no Gate 2 measurement.
- No retained `.olean` bytes; the comparisons use recorded hashes.
- No acceptance, qualification, capacity, protection or memory-safety claim. Prepared-S2 and native stay HELD.
- No official demonstration and no phase completion.

## D20-GQ7 — R8 R5, the N05 harness hardening (test-only): owned handles kept until closure succeeds, the admitted source identity checked before link, retained x and K reparsed, and a middle-row decode-failure control

SOURCE — This commit adds R8 R5's seven test-only paths (five modified, two added) and this section. No production compiler path changes. Codex F's
external runner delta is not committed. Its parent `46f02cc` differs from the replayed base `769aed9` only in `AGENTS.md`.

**What R5 does:**
- **Handles:** the harness keeps every owned handle (thread, the stdio duplicates, root, job and any extra) until its close succeeds, and clears its
  guard only when all are resolved. This closes B0261-R01 under the synchronous-close model. Asynchronous interruption after a successful OS close is
  outside it.
- **Identity:** every N05 link compares the admitted source identity with the actual source before the shared link counter.
- **x and K:** the shared invocation validation (`association.rs`) reparses the retained bytes and checks both x and K, and the adapter joins native x
  to the frozen invocation.
- **The middle-row control:** `integration.rs`'s injection seam lets row 0 complete before row 1 receives invalid tag 3. Row 0 is BLOCKED_PUBLICATION,
  row 1 fails at decode with its own InvalidResult, and row 2 is admitted and NOT_RUN, with one shared cleanup and zero publication.
- **Unchanged:** the decoder, the link body, the execution and closing order, the funding calculations, the frozen expectations and mapping, and
  PASS_RULES.

**The order** (my decision `958c36c3…`, §1): R8 R5 commits after R9 and before act two's RC Part 2, because it changes shared receiver files that act
two's F1 can reach. N05's original result is never replaced.

**The gates:**
- **The author package:** Codex F 0161, PARTIAL. Its v5 selection compiled and ran, then FAILED in finalization on a decoder-witness KeyError. v6
  fixes the adapter and was native NOT RUN.
- **The source review:** Codex C 0338, CLOSED WITH NOTES.
- **The account review:** Codex B 0264, SOUND WITH NOTES. B0261-R01 is closed. No complete host peak, process-memory or capacity bound is supplied.
- **The replay:** Claude C 0138, MEASURED-GREEN, on `769aed9` + R8 R5 in both configurations. This was v6's first native run.
  - It compiles with 0 errors, and the warnings equal their twins (check 174 = 174, test builds 70 = 70).
  - All 82 rows meet their expectation (46 PASS, 36 IGNORED).
  - R8 R5's N05 capture, run as an unlocked author dry run (this is not N05), passes in both configurations. Every result row's outcome equals the
    locked N05 run's, with 0 differing rows in each of the six tables, and R5's identity controls pass.
  - Every preserved capture's GQ lines equal the sealed R9 replay's (38/38).

**The applicability record** (Claude C 0138, `APPLICABILITY_R8R5.json` `f791157a…`):
- **The five N05-locked files R8 R5 changes:** `integration.rs`, `association.rs`, `panel/n05.rs`, `panel/n05_binding.json` and the locked adapter
  `tools/codex/gq_n05.py`.
- **New paths, not in the lock:** `n05/r5.rs` and `n05_r5_source_bindings.json`.
- **Rerun on the R8 R5 tree:** the default mode, and the configured R3 15, R5, R6, R7, R9 e3 and R8 R5's N05 capture, in both configurations.
- **N05's PASS covers `78d8b7b` only.** The existing lock would refuse this image. The dry run's row-for-row equality is not a locked or decisive
  run; a new N05 attempt would need a new lock, review and run card.

**The act-two diagnostic** (Claude C 0138, not part of this commit): R8 R5 alters no F1 baseline row. A control image without R8 R5 is byte-equal in
all 293 runtime files. F1's repair, profile and flow identities differ from the pre-R9 baseline, because F1 hashes R9's `registry.json` into its
repair profile; the outcomes are unaffected.

**The evidence table** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| The author package | Codex F 0161, R8 R5 | `5125a8c6…` |
| The source review | Codex C 0338, CLOSED WITH NOTES | `ae127920…` |
| The account review | Codex B 0264, SOUND WITH NOTES | `fb05d481…` |
| **The replay** | Claude C 0138, MEASURED-GREEN | `e97d30c4…` |

**Non-claims:**
- A PARTIAL milestone, with qualified domains NONE.
- No transfer of N05's result to this tree.
- No asynchronous-interruption, host-peak, process-memory or capacity claim.
- No acceptance, qualification, protection or memory-safety claim. Prepared-S2 and native stay HELD.
- No official demonstration and no phase completion.

## D20-GQ8 — Act two's W1 record: RC Part 2 is not admitted for W1 under the frozen comparator, after one disclosed corrective second application

SOURCE — This docs-only commit records act two's W1 outcome. It changes no source path.

**The run and its first checks:**
- **The run:** Claude C 0141, RC Part 2, one unattended block, COMPLETE with no stop. 167 native commands: 45 compiles, 45 discoveries, 13 native
  negative controls, 62 selected runs (20 positives, 42 mutants) and 2 version probes.
- **The receipt audit:** Codex B 0278. Every population and identity join passes, and the location rebind is ACCEPTED. Its two controller findings
  are dispositioned by my decision `e1667031…`:
  - B0278-01, the guard's sampling cadence, is resolved for this run's observations: intervals reached 1.20 s, accepted as at most 0.2 s late.
    Endpoint samples were not serialized, and this run's endpoint and drain coverage remains unproven; those limits remain disclosed.
  - B0278-02, command 117 (u29) not drained, led to M057's targeted rerun: Claude C 0143, COMPLETE, with every drain clean.
- **The independent classification:** Codex C 0353/0354, sealed before any comparator output.
  - All 60 rows: 34 DETECTED, 6 INCONCLUSIVE, 1 EQUIVALENT, 4 NOT BINDABLE, 14 OUTSIDE_CLAIM, 1 DEFERRED; no conclusive SURVIVOR.
  - All 20 required positives pass.
  - C's three campaign holds are dispositioned by Addendum 1 `fe295ce4…`. Its erratum, Addendum 2 `bf2832ea…`, reopens C353-03 as a disclosed
    limitation of the original runner.
- **The paper adjudication:** Codex B 0285 ruled on the disputed rows after the run's results were known. Its rulings are post-result labels,
  disclosed as such; they grant no W1 credit.
- **What the original runner didn't record:** my decision `af421424…` and its Addendum 1 `4b8c88f7…`, from Codex E's code-only record contract. Each such
  fact is a disclosed limitation of this run only, never a source of credit.

**The decisive instrument:** Codex D's comparator.
- **R12,** with the v5 binding `084989b6…` and my F seal pin record `21f85784…`.
- **Codex G 0059:** CLOSED WITH NOTES.
- **Codex D 0315:** the r4 suite PASS, 127/127.

**The first application:** Codex M 0015, the non-author operator, on R12.
- The comparator exits 2. Campaign validity is false, and `W1_admitted` is false.
- The 60 rows split 41 INCONCLUSIVE, 14 OUTSIDE_CLAIM, 4 NOT_BINDABLE, 1 DEFERRED, with 18,662 issues.

**The correction and the owner's decision:**
- **Codex D's R13 changes only two filesystem I/O behaviours:** opening sealed members by plain-form paths, which failed for a 265-character member,
  and case-sensitive Windows path equality. It changes no rule, schema or disposition.
- **Codex G 0060:** CLOSED WITH NOTES.
- **The owner chose "One disclosed rerun"** (record `f5d40ce1…`, raw line `fd86d60c…`, transcript line 146978).

**The disclosed second application:** Codex M 0019, on R13, once, with no retry.
- The comparator exits 2. Campaign validity is false, and **`W1_admitted` is false.**
- **The dispositions are byte-identical to the first application's:** `DISPOSITIONS.json` `e1dcf857…` (my check). `W1_SCOPE.json` differs only
  in `recording_disclosures`.
- **The issues fall from 18,662 to 96:**
  - 89 recorded-join issues;
  - 4 positive failures: P28 and P29, in both configurations (16 of 20 positive runs pass);
  - 1 material join: the twelve frozen metadata occurrences, whose original bodies seal 141 does not retain;
  - 1 type issue, reported as `$.done.stop: expected string if present; got NoneType`;
  - 1 R7 validation remainder.

**The reconciliation:** Codex B's method R6.
- **Its reviews:** Codex M 0018 for R12, and Codex C 0376 for R13; both CLOSED WITH NOTES.
- **Codex M 0020 applied it once to each application:**
  - **R12:** RECONCILED_WITH_DISPUTES. 19 rows agree and 41 are disputed. There are 50 disagreement records against C's classification and B's
    adjudication: 43 on category and 7 on inconclusive reason. There are 2 D3(a) campaign gaps.
  - **R13:** REFUSED, "post-run comparator source identity mismatch". M's second packet nests the source pins under `packages.D`, and the reader
    expects them at the top level. The comparator dispositions, categories and reasons are byte-identical (SOURCE). No R13 reconciliation report
    or rows were emitted; M 0020 marks the comparison between reconciliation applications NOT AVAILABLE. The R12 reconciliation remains an R12
    result. The method was not applied again.

**The positives disagreement:** C's classification has all 20 positives passing; the comparator fails P28 and P29.
- **Codex M 0021's factual trace:** in all four failing runs, the raw `SELECTOR.json` records a top-level `original_row` of 0. The request's
  `original_row` and the frozen positive entry are both null.
- **The comparator's check:** R13's strict one-positive and original-row identity check (`rc2_operations.py:527–531`) requires the top-level value to
  equal the frozen entry. C's positive checks don't compare that field (INFERENCE, M 0021). My own check confirms the four values and the source line.
- **Not a recording limit:** the value is recorded, with a different value from the expected null. It is not a fact the original runner failed to
  record, so the recording-limits decision doesn't cover it.
- This record makes no ruling on which side is right.

**The W1 outcome:**
- **W1 is not admitted.** Act two's RC Part 2 gives no W1 credit, and no detection, survivor or rate claim.
- No further comparator application to the original act-two run without a new owner decision.
- Act two's place in the launch is the owner's Nov 2 act/scope decision.

**The evidence table** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| The run | Claude C 0141, COMPLETE | `b02f4145…` |
| The receipt audit | Codex B 0278 | `767068ea…` |
| The independent classification | Codex C 0353/0354 | `055763ca…` |
| M057's targeted rerun | Claude C 0143, COMPLETE | `8f4f54e9…` |
| The paper adjudication | Codex B 0285 | `baaf9b2f…` |
| The record contract | Codex E 0072 | `157b331b…` |
| The comparator R12 | Codex D 0314 | `bb470d6d…` |
| Its recheck | Codex G 0059, CLOSED WITH NOTES | `7bcea59a…` |
| Its r4 suite | Codex D 0315, PASS | `b006e4da…` |
| **The first application** | Codex M 0015 | `8d765a21…` |
| The comparator R13 | Codex D 0316 | `6858ca2a…` |
| Its recheck | Codex G 0060, CLOSED WITH NOTES | `7d70b2b6…` |
| **The disclosed second application** | Codex M 0019 | `1077b1a3…` |
| The reconciliation method R6 | Codex B 0306 | `a8939371…` |
| Its reviews | Codex M 0018 (R12) and Codex C 0376 (R13), CLOSED WITH NOTES | `a442071e…`, `2d895a49…` |
| **The reconciliation applications** | Codex M 0020 | `32615ee3…` |
| The positives trace | Codex M 0021 | `6893c717…` |

**The decisions and authority:**
- the owner's record `f5d40ce1…`;
- my decisions `e1667031…`, `fe295ce4…`, `bf2832ea…`, `af421424…` and `4b8c88f7…`;
- the standing delegation `4279ea86…`.

**Non-claims:**
- No ruling between the comparator and C's classification, and no comparator-correctness claim.
- No acceptance, qualification, capacity, protection or memory-safety claim. Prepared-S2 and native stay HELD.
- No official demonstration and no phase completion.
- Act one's N05 PASS (D20-GQ5) is unaffected.

## D20-GQ8 erratum E1 — what my decisions required the W1 record to state, and D20-GQ8 omitted

SOURCE — This docs-only erratum adds disclosures to D20-GQ8, which stays as committed. It changes no outcome: W1 stays not admitted. It changes no
source path.

**The summary wording** (my round-4 decision `6dda41b4…`, R4-D4): RC Part 2 "completed all 167 planned commands, with disclosed controller
nonconformances". This replaces D20-GQ8's "COMPLETE with no stop" as the summary of the run.

**What was registered before the results, and what came after** (R4-D3 keeps them apart):
- **Before:** my W1 acceptance rule D3 (round-3 decision `b4c23a0e…`, written 10-24 22:05 CT, before the runner's `run/SEAL.json` timestamp of
  10-24 23:17:05 CT). It requires:
  - (a) a valid campaign, in which every required positive passes; a failure there blocks W1;
  - (b) independently checked dispositions of all 60 rows;
  - (c) an explicit claim scope, by row ID;
  - (d) the usual writer gates.
- **After, each disclosed as post-result:**
  - the controller dispositions;
  - the recording-limits decision and its Addendum 1;
  - Codex B 0285's adjudication;
  - the comparator's I/O correction (R13);
  - the owner's one-rerun decision.
- **D3 applied:** leg (a) fails, because the comparator fails positives P28 and P29 (D20-GQ8). So W1 is blocked under D3 itself, and there is no
  claim scope under (c).
- **The comparator's 60 rows by ID,** for the record: `DISPOSITIONS.json` `e1dcf857…`, identical in both applications.
  - **INCONCLUSIVE (41), with the reported reason for each ID:**
    - H56-M001, H56-M002, H56-M003, H56-M004, H56-M005, H56-M006, H56-M007, H56-M008, H56-M009, H56-M010, H56-M011, H56-M012, H56-M013, H56-M014,
      H56-M015, H56-M017, H56-M018, H56-M019, H56-M020, H56-M025, H56-M026, H56-M027, H56-M029, H56-M030, H56-M031, H56-M032, H56-M033, H56-M034,
      H56-M035, H56-M036, H56-M037, H56-M039, H56-M057: `required common or same-adapter positive failed/missing; no dependent credit`.
    - H56-M021, H56-M022, H56-M023, H56-M024, H56-M056, H56-M059: `Own predicate consumes excepted evidence: R5-G09-02 current invocation joins`.
    - H56-M040: `Own predicate consumes excepted evidence: R5-G07-03 kn_request.request exact sealed reference; R5-G09-03 Repair patch
      fresh_request_id/fresh_invocation_id/E2_entry_sha256`.
    - H56-M060: `Own predicate consumes excepted evidence: R5-G09-01 exact runtime array contents; R5-G09-02 current invocation joins; R5-G09-03
      Repair patch fresh_request_id/fresh_invocation_id/E2_entry_sha256; R5-G09-04 exact canonical result-flow digest`.
  - **OUTSIDE_CLAIM (14):** H56-M041, H56-M042, H56-M043, H56-M044, H56-M045, H56-M046, H56-M047, H56-M048, H56-M049, H56-M050, H56-M051, H56-M052,
    H56-M054, H56-M055.
  - **NOT_BINDABLE (4):** H56-M016, H56-M028, H56-M038, H56-M058.
  - **DEFERRED (1):** H56-M053.
  - These are the comparator's reported statuses and reasons; none grants W1 credit.

**The exposure** (R4-D3):
- Codex C's per-row classification was sealed before any comparator output.
- Codex D authored comparator R0 with no classification or result in its cards (D 0295 and D 0296).
- **D's R1 card (D 0298) pinned my controller-findings Addendum 1 `fe295ce4…`.**
  - It carried C's aggregate classification, C's six INCONCLUSIVE row IDs and the rows C flagged, but no raw campaign results.
  - D disclosed this exposure and excluded those outcomes from its predicate derivation (D 0298).
- **Codex B's source review of R1 (B 0283)** found no observable aggregate count-fitting mechanism, while preserving D's disclosure. It does not
  establish perfect blindness.
- The comparator is therefore independently implemented, not classification-blind. Its source was independently reviewed (B 0283; Codex G 0059 and
  0060).
- **The six R1 design disagreements required by R4-D3:** H56-M013, H56-M014, H56-M015, H56-M029, H56-M030 and H56-M031. C's ledger labelled them
  DETECTED; R1 held them INCONCLUSIVE for its boundary/reach/closure limits. These were source/predicate disagreements, not results of an R1
  campaign application.
- The later R12 reconciliation reports 41 disputed rows against the unchanged references (D20-GQ8). Those disputes are not resolved.

**What the original runner didn't record** (my recording-limits decision `af421424…`, rule 4):
- **The excepted items,** from Codex E's code-only record contract:
  - a complete campaign and attempt envelope;
  - the full actual child environment;
  - exact nanosecond clocks and serialized endpoint samples;
  - OS process-image receipts;
  - a timestamped proof that each lease didn't exist before its run;
  - complete canonical run and control envelopes;
  - full owned-closure proofs;
  - exact runtime array contents, with their native encoder proof.
- **Codex B's receipt audit (B 0278) independently establishes only parts of these:**
  - the population and identity joins;
  - the slot release;
  - the samples and minima;
  - the builder markers and their environment digest;
  - the executables' identity;
  - the lease namespaces and installation joins;
  - the controls;
  - the controller's ordering.
- **Each excepted item with its partial B 0278 evidence** (INFERENCE from the cited audit; none substitutes for the missing fact):

  | Excepted item | B 0278's partial independent evidence | Still not established |
  | --- | --- | --- |
  | Complete campaign/attempt envelope | Population and identity joins, controls and controller ordering | A complete canonical campaign/attempt envelope |
  | Full actual child environment | Builder markers and their recorded environment digest | The full actual child environment |
  | Exact nanosecond clocks and serialized endpoints | Logged samples and minima | Exact clocks and endpoint/drain coverage |
  | OS process-image receipts | Executable identities and build/launch joins | OS process-image receipts |
  | Timestamped lease nonexistence before each run | Lease namespaces and installation joins | A timestamped precreation nonexistence proof |
  | Complete canonical run/control envelopes | Process/run population joins, controls and controller ordering | Complete canonical envelopes |
  | Full owned-closure proofs | Slot release and recorded controller ordering | Complete job/handle/owned closure; the original u29 drain remains unproved |
  | Exact runtime arrays and native encoder proof | No such proof is established by the cited partial-evidence list | Exact runtime arrays and their native encoder proof |
- **The comparator R13's report** records 30 campaign-level `NOT_RECORDED_BY_ORIGINAL_RUNNER` entries, covering 26 distinct fields. None is
  eligible for credit.
- **Rule 4's wording doesn't apply.** Rule 4 expected the record to state campaign validity as "valid with disclosed recording limitations". But the
  comparator computes campaign validity false on other issues (the P28 and P29 positives, the material join and the type issue), not on these
  exceptions.

**C353-03, the original runner's binding check** (Addendum 2 `bf2832ea…`; Codex E 0069):
- **What `runner141.py`'s `bind` refuses:** wrong bytes, a wrong rebound subject and a wrong configuration, including its nested working directory.
- **What it accepts:** four of C's seven literal mismatch cases:
  - the legacy top-level `subject_id`, `plan_id` and `working_directory`, which it doesn't read;
  - a coherent substitution of a baseline executable for `G2-SHARED-PLAIN`.
- It doesn't compare the receipt's executable path with a separately expected executable.
- **The M057 rerun's `bind` (`m057ctl143.py`)** refused that substitution. It doesn't read the legacy fields either.
- This is a disclosed limitation of the original runner.

**M056 and M059** (R4-D2): Codex B 0285's DETECTED rulings are qualified by an invalid-scalar diagnostic: the failing probe did not use an owned root.
Actual owned release and terminal both passed. These are not owned-release failures. This qualification and ruling are post-result, grant no W1
credit and change no historical ledger. The comparator has both rows INCONCLUSIVE.

**The evidence added** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| The comparator R0 | Codex D 0295 and 0296 | `2ed42798…` |
| The comparator R1, with its exposure disclosure | Codex D 0298 | `c50cf1ac…` |
| The source review of R1 | Codex B 0283 | `009c8f5f…` |
| The structure extract and bind controls | Codex E 0069 | `ac1bd940…` |

**The decisions:** round 3 `b4c23a0e…` and round 4 `6dda41b4…`, beside those D20-GQ8 lists.

**Non-claims:** as in D20-GQ8. This erratum changes no disposition, verdict or claim.
