# Loom decisions — 2026-10-19

## D19-R3 — L2 R3: the single-leg LF-SCAN is admitted at the private Interpreter entrance

SOURCE — This commit (Claude B's R3 G-COMMIT) records L2 R3 R15 (16 paths) and FAMILY_C R3 (2 test-only paths) on `d9585d4`.
- The combined post digest is `5ab9718f…` (Codex F 0121 `APPLY_MANIFEST.json` `8f885c81…`; patches R15 `4975fce3…` and FAMILY_C R3 `41ea059e…`).
- This follows G-MEASURE **MEASURED-GREEN**, the independent PARTIAL measurement (Claude C 0109, OUTPUT `86caf9ff…`), on `777dd94` plus the same two patches.
  - 1,859 rows: 1,849 PASS and 8 IGNORED, and both suites MATCH their inherited baseline (the inherited 7 FAILED and 9 IGNORED in each configuration).
  - C0299's census predicates over the 53 recipes: 599 PASS, 196 NOT OBSERVED (by construction) and 0 FAIL.
  - The qualification-only holds are named, never claimed: the S13n–S13r per-fault physical provider census (NOT RUN); complete numerical provider and stack availability, usable size and overgrant, and the A1–A5 physical promises (NOT OBSERVED); an independent full offline pre-window replay and cross-run equality (NOT AVAILABLE by design).
  - The runner's should-panic parse gap is a runner finding, not an R3 one: its suite pattern missed libtest's `- should panic` form, so it reported both suites as BASELINE CHANGED.
- `777dd94..d9585d4` changes only `src/compiler/private_p0_s1/tests/lean_m1_bridge.rs` (test-only) and `docs/roadmaps/LOOM_DECISIONS_2026-10-18.md` (docs only), none of the 17 paths; the commit-time checks cover the test file (card 0199 HANDOFF:62-64).

What the compiler allows from this commit, exactly as the R3 gate states:
1. **The single-leg LF-SCAN is admitted at the private Interpreter entrance, and nowhere else.**
2. **SCAN-mode calls retire the arguments their callee consumes.**
3. **SCAN mode admits `main`'s two declaration-initializer environments exactly.**

**The admitted domain** (Claude A decision `c5a48d68370dad5f32c655d774f51d6cf49d50681a58c98fb2bc12f0322f21c4` section B, L01; Claude I 0006): admission is a structural class around the scan leg, not the literal T4 program. The report body, `main`'s other instructions, extra I64 entry parameters and leg order are not pinned.

**The construction-route term (M01)** (Claude A decision `c5a48d68…` section B; Claude G 0027's addendum R1, OUTPUT `c8a63a01…`; Codex B 0233, ACCEPTED WITH NOTES, OUTPUT `2d9ce3bb…`). In `777dd94`, `validate_module` refused SCAN. R3 makes construction-time SCAN validation reachable, as new pre-run checking work under the owner's :21 exception ("finite and accounted"). The account names this term on paper, per successful validator pass over the admitted class. L is the number of lending fallbacks (`task_call_targets` invocations) in one task-loop traversal, and the guards give L ≤ 2:

| Per validator pass | General | T4 (L = 1) | L = 2 |
| --- | ---: | ---: | ---: |
| Structure calls | 1 + 2L | 3 | 5 |
| Scan-preparation calls | 12 | 12 | 12 |
| Emissions | 3 + 6L | 9 | 15 |
| `require_realized` guard runs | 27 + 6L | 33 | 39 |
| Parent chains | 14 + 4L | 18 | 22 |

- **The passes:** install plus one Interpreter construction is two passes (emissions / guard runs / chains: T4 18 / 66 / 36; L = 2 30 / 78 / 44). An installation plus one census invocation's two constructions is three passes (T4 27 / 99 / 54; L = 2 45 / 117 / 66); for a shared installed module, that is a conservative upper charge (B0233-N01).
- **Work and storage** stay module-symbolic. L changes work, not the transient peak. No numerical heap, stack or supply is claimed.
- **The prepared entry does not move:** it reaches no lending call, so its 9 emissions, 7 guards, 6 chains, 1 derive and 4 requirements routes stand.
- It is NOT MEASURED by this G-MEASURE, because the census arms after construction. L = 1 is not proven, so L = 2 is priced. Q, V_prov outside T4, bytes and stack are NOT OBSERVED.
- Codex B 0233 cleared M01's paper-review condition for G-COMMIT; that review does not clear G-COMMIT as a whole.

**Outside the admitted class (N-SCOPE)** (Claude A decision `06611ac7…` section 3; the bound verified by Codex B 0233). Construction validates before the entrance admits. So an installed SCAN module that passes construction-time validation but is later refused by K11 or K13 still pays its construction pass. Let L′ be its actual lending fallbacks per full task-loop traversal, F its function count and C_indirect its CallIndirect count. One complete successful pass then costs 1 + 2L′ ≤ 1 + 2C_indirect structure calls, 2F scan-preparation calls, 3 + 6L′ emissions, 3 + 6L′ + 4F guard runs and 2 + 4L′ + 2F parent chains.
- This is a **finite, unmeasured term, outside the admitted-class account**: finite for every finite validating module, with no uniform numerical cap.
- Neither F = 6 nor L′ ≤ 2 carries over from the admitted class. The formula covers a complete successful pass, not one the validator itself refuses.
- Claude A rules that this complies with the owner's :21 exception, "finite and accounted" (owner record `bbba392e…`).

**Latent defects and a limit, carried forward** (Claude A decision `c5a48d68…` section B; Claude I 0006, OUTPUT `534259a9…`; reachability: Claude H 0025, OUTPUT `8beaa201…`, paper INFERENCE from cited source lines):
- **L02** (`interpreter.rs:2904`): a P1 binding refusal is cleaned up with the call's post-call row, which leaves out the unretired atom, so cleanup refuses and both environments survive.
- **L03** (`interpreter.rs:3254`): E3b releases the environments after the store commit, with their owner records already cleared; the comment at 3202 overstates what was prechecked.
- Claude H 0025 finds **L02 and L03 UNREACHABLE for the admitted class**, and both fail closed. Neither blocks this commit. Each is carried into **R3.1** as a recorded latent defect, with its own targeted evidence there (the R3.1 design is Claude I 0007, OUTPUT `65acd29f…`: PROPOSED, not run).
- **L04 and L05** (test controls; `scan_admitted_tests.rs:1009` and `:524`) are carried to R3.1. The R14 controls never include a live moved-Realloc successor or a live Zeroed birth at pool start, and "overflow at each site" never asserts that the six failing sites are distinct.
- **N06** (the two 28-action cleanup holders, sized from the fixture): Claude H 0025 finds it UNREACHABLE for the admitted class, with a derived bound of 3 (2 environments + 1 arena owner) against the fixture-sized 28. It goes to the limits ledger (Claude F 0028, OUTPUT `5011a0fd…`, row L15). If it blocks the next increment, it goes to the owner under "question the spec".

**Authority:**
- The owner records, each verified by file SHA-256 and the named raw line (R3_CARD_R9's table):
  - `owner-record-2026-10-13-exits-now-then-l2.jsonl` `58207056…`;
  - `-10-14-l2-milestones-count` `5e5a2a6e…`;
  - `-10-15-l2-r2-d1-real-loop` `f78a1b8f…`;
  - `-10-16-s2-signoff-l1d5-l2r2-scope-author-runs` `11df2b26…`;
  - `-10-16-checkpoint0-familyc-nativeskip-packet` `5f3ff67e…`;
  - `-10-16-codex-link-r3-account-smoke-familyc` `1899b8a7…`;
  - `-10-16-familyc-keep-after-h0018` `0338c8fe…`;
  - `-10-16-r3-checking-oom-stop-allowed` `bbba392e…`;
  - `-10-16-decision-delegation` `4279ea86…`;
  - `-10-17-overnight-decisions` `74e8b994…`.
- Claude A, under the delegation:
  - ruling `08bac469…` (R3 boundary; D-ENV uses E3b);
  - decisions `46028202…` (F-1 repair direction), `f43988c0…` (G-R2 O03 disposition), `47007a77…` (FL8b option A; D1 condition 4's successor);
  - `7a1bca98…` (`sequence_ownership.rs` append-only scope);
  - `56f531de…` (R13 diagnostic-publication exception and the 16th, test-only path);
  - `02736274…` (R14 Q4 oracle correction);
  - `2f1539c3…` (the author-green queue);
  - `c05fe2bb…` (FAMILY_C R3 class C repair and the corrected baseline control);
  - `a1c861c2…` (G-MEASURE: compact census publication, plan and schedule);
  - `c5a48d68…` (G-MEASURE launch rulings, and the dispositions of Claude I 0006's findings: M01, L01–L05 and N06);
  - `06611ac7…` section 3 only (N-SCOPE).

**Evidence** (OUTPUT_BINDINGS SHA-256):

| Gate | Delivery | OUTPUT |
| --- | --- | --- |
| G-SMOKE | Claude C 0105 SMOKE-GREEN | `1f9335bc…` |
| G-R3-SRC | Codex F SOUND WITH NOTES | `0d47a441…` |
| G-R3-ACC | Codex B 0231 ACCEPTED WITH NOTES (after 0230) | `5ba6239d…` |
| G-C47 | Codex C 0300 SOUND WITH NOTES | `8a3f7422…` |
| G-CLASS | Codex B 0229 ACCEPTED WITH NOTES on Codex D 0228 | `02a5a375…` |
| G-PROV | Codex C 0299 ACCEPTED WITH NOTES on Codex G 0015 | `dc8f5251…` |
| G-CLEAN | Codex H SOUND WITH NOTES on Codex G 0014 | `377d79f0…` |
| G-PREP / G-FUND | Codex G L2F-03 R6 / L2F-15 R4 (600cadad…), closed by Codex B 0231 ACCEPTED WITH NOTES (G-FUND cleared on paper, conditional on G-SMOKE binding the same bytes, which 0105 does: 5ab9718f…; G-PREP's legacy component keeps its original conditions) | 5ba6239d… |
| G-MEASURE | Claude C 0109 MEASURED-GREEN (the independent PARTIAL measurement) | `86caf9ff…` |

Full hashes are in GATES.json (card 0199); the G-COMMIT additions are bound in full here:

| Delivery or decision | SHA-256 (OUTPUT_BINDINGS, or the decision file) |
| --- | --- |
| G-MEASURE, Claude C 0109 | `86caf9ff2281f83f419423ae90c926f829946db4f03d2b578e432163156c7f31` |
| M01 addendum R1, Claude G 0027 | `c8a63a01fef384f27be696d7ed2d03280bcbc9b058e09bf887604f9281a8b7b0` |
| M01 review, Codex B 0233 | `2d9ce3bb81e2443143ce422fdbdb5698b5650b7d2ad110883153fc4203e74aa2` |
| Cross-model review, Claude I 0006 | `534259a9e3d2409df241cc611a1eff8d7c55f8f0175888bd819fe7fc20bbfd86` |
| Reachability, Claude H 0025 | `8beaa2012de30a26f8c97a26ab88472f3afa8b92c3ae7a81f3b1065e86ae8c53` |
| R3.1 design, Claude I 0007 | `65acd29f4b745e44f4fd152dc8f4e03a22b268d0f9acd3768962a442fd1cd71b` |
| Limits ledger, Claude F 0028 | `5011a0fd12e3e7f0ff2807c1c82e57e8d3a3d9adcb4eb182e00e8b532afc2435` |
| Claude A decision `06611ac7…` | `06611ac7fdec58e6005effa9ed6e496554d308f0be0aa8b97b90200b55c1dcf5` |

**Non-claims:** a PARTIAL intermediate milestone under the owner's two-tier bar. Qualified domains **NONE**.
- No capacity, protection or memory-safety claim.
- No L2, S2 or phase completion, and no official demonstration.
- Native L2 stays held.
- No integrated entry: the single-leg LF-SCAN is admitted at the private Interpreter entrance only; the integrated (wider-population) variant keeps its two refusals (FL8a).
- No claim beyond the gate's three admissions.
