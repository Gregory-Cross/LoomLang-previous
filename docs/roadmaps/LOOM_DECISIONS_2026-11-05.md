# Loom decisions — 2026-11-05

## D1105 — The fully checked work is paused, and the decisions of 2026-11-05 it leaves on record

SOURCE — On 2026-11-05 (Central time; the transcript stamps are UTC, all 2026-11-05) the owner made the decisions below in Claude A's session, and
Claude A issued the rulings cited with them. Claude A routed them to Claude D (card 0240) to record here.
- **Who records it:** Claude D, as the repository writer, who records semantic decisions (the owner's decision of 2026-10-28; AGENTS.md).
- **The transcript:** session `05db4389-6c9f-4205-80ce-f7b1bc844d93`. Line numbers are 1-based, and each line is hashed without its line ending.
- **Verified:** Claude D checked all 15 raw lines below against that transcript, and each owner line's text and timestamp against its record.
- **Claude A's rulings** are operating rules under the owner's standing delegation. They are cited by path and hash, and quoted byte for byte
  where quoted.

This record adopts nothing beyond the records it cites.

### 1. The fully checked work is paused

**The owner's decision: option A, mostly** (SOURCE).
- **The record:** `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-11-05-pause-fully-checked-partial-route.json`, SHA-256 `aab3e97bdfc8a43f0d9a76fcc388ae0a163caa65e032b3a4327fe4015d017527`.
- **Its lines:**
  - Claude A's question: line 237090, raw-line SHA-256 `9296bf020b9c6667c33c6635b7ee498946ef20b625a0cadd578c6a155bcedadf` (2026-11-05T19:30:27.852Z);
  - the owner's answer: line 237092, raw-line SHA-256 `156f41e14cb14a2b73b02857b80370864df7671dc5d175a535893e4950604b7e` (2026-11-05T19:35:08.243Z).
- **The owner's words** (quoted from the record, which match the raw line):

> Yeah I think we'll go with A mostly but maybe we should consider continuing to do some work on it before too long

- **What the record authorizes** (its `authorizes_only`, quoted):

> Option A, mostly: pause the work on making the compiler fully checked, and go partially checked so effort can focus on SRE/LoomLab and other things; as Claude A's option A described: stop the native-plan work, the earlier-stage work and the V5 switch-over with nothing deleted, F01 no longer applies, one Opus agent scopes the partial route and tests the plan's needs on real programs, and SRE/LoomLab design starts on Claude Opus. The owner adds that the team should consider continuing some work on full checking before too long, so the pause gets a planned look-back rather than an open end. It adopts no compiler semantics, profile or route by itself: the partial route still needs its scope, reviews and the normal patch, measurement and commit gates, and no claim that the compiler is verified is permitted.

**Claude A's rules for the pause** (SOURCE): `C:\Users\grego\.codex\reviews\_relay\inputs\claude-a-decision-2026-11-05-pause-and-partial-route.md`, SHA-256 `48f3bf7aaa6c7db207311288d91a3d1e09c0447fbae70372ec1900fcd75bbee9`.

**What stops** (its rule 1, quoted byte for byte):

> 1. **Stops now, with nothing deleted:**
>    - Q0: P1 R2 is not sent, and P3 to P6 don't start. P1 R1 and Codex O's findings stay on record, including O040-F01, still open.
>    - the C12A staged work and the rest of P0;
>    - the V5/EffectAudit switch-over;
>    - G1's conversion, which follows V5 by the owner's record `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-11-05-f04-g1-follows-v5.json` (SHA-256 `d312c5bea08b6bf13bce73598409ec5b106026dec715bc075c3afbd2b655850b`). Design R2 is not sent, and the design's open findings stay on record.
>
>    F01 no longer applies, because January's native finish line is no longer the plan. Every hold and finding stays recorded as it is: a pause closes none of them.

**What "partially checked" means** (its rule 3, quoted byte for byte):

> 3. **"Partially checked" means:**
>    - Every check the compiler has today stays on. The missing usage-audit gate is filled by the repaired lattice checker, never by a no-op.
>    - Anything that passes through that gate says so, in a way no later step can mistake for a qualified result.
>    - Under the owner's two-tier bar, this is a PARTIAL milestone that names no qualified domain. Nobody claims the compiler is verified, or any memory-safety, capacity or protection property for real workloads.
>    - Results that matter get checked outside the compiler, by Lean proofs and independent answer-checkers.
>    - The route takes the ordinary patch, review, measurement and commit gates. A rule inherited from the full audit's qualified publication applies only if it protects this route's actual claim, and each author says which rules those are and why.

**No verified-compiler claim** (SOURCE): the owner's record says "no claim that the compiler is verified is permitted", and rule 3 says the same in
its own terms.

**The look-back, by 2026-11-19** (its rule 5, quoted byte for byte):

> 5. **Look-back:** at the first fortnightly rebalance, 2026-11-19, or sooner once Claude D's scope and Claude S's brief are in and reviewed, I bring the owner how much full-check work to resume, using Codex A's restart note.

**It adopts no route yet** (SOURCE): the owner's record says it "adopts no compiler semantics, profile or route by itself", and that the partial
route "still needs its scope, reviews and the normal patch, measurement and commit gates".

**What it supersedes** (SOURCE: the two records' `authorizes_only`): the earlier "Do not start SRE/LoomLab design now". The later record starts
that design. The earlier record's stop of the TSP discovery trial stands.

**The earlier decision, superseded only in that part** (SOURCE).
- **The record:** `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-11-05-bold-tsp-stop-sre-later.json`, SHA-256 `bd36faa97a41daa872f9df727f810fb2772bb956209acd68d78c14eb369392b0`.
- **Its lines:**
  - Claude A's question: line 235646, raw-line SHA-256 `54e0a86ea6d2ab2ee50f7b3ef971867d8eafc2f9334efd142b4076fdad13676e` (2026-11-05T13:14:29.657Z);
  - the owner's answer: line 235654, raw-line SHA-256 `5c5ca148fd8585e0f3e334c4a222ecfe9ec9d4e28634d0df20de25893db0d49d` (2026-11-05T13:17:48.783Z).
- **The owner's words** (quoted from the record, which match the raw line):

> yeah let's stop that and let's not start on designing the SRE, I trust our 2 month planning we did just recently and we can start on SRE?LL as we get closer to having those missing features

- **What the record authorizes** (its `authorizes_only`, quoted):

> Bold aim (i): stop the TSP discovery trial (the X2 preflight in Claude S 0043 and 0045; nothing ran; Codex K's 0076 review and 0077 recheck are filed, not acted on). Do not start SRE/LoomLab design now; begin SRE/LoomLab work as Loom gets closer to the language and execution features it needs. The recent two-month portfolio plan stands. E2 continues under its existing authority.

### 2. The native-path choice, now paused

**The owner's decisions 1 and 2: the portfolio and option 2C** (SOURCE).
- **The record:** `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-11-05-decisions-1-2-4scope-buildspeed.json`, SHA-256 `cc30ea1c49c980a01961ab5a311fa2597ce09588354a8f87a99272b4e28ec291`.
- **Its lines:**
  - Claude A's question: line 233833, raw-line SHA-256 `03d2be280bd4ddf2628d7fc025081c86bbe4e20e6c07c4a532a897ff0bf16a63` (2026-11-05T10:44:19.202Z);
  - the owner's answer: line 233972, raw-line SHA-256 `7222b44abfc9608e76215bcbe5ce56e4de77dc2ea6618cabcc554b2eb8c92477` (2026-11-05T11:09:07.625Z).
- **The owner's words** (quoted from the record, which match the raw line):

> well 1 i guess we'll go with A but I'd like to through a few % at balanced and bold like 41/37/22 i like with the bold aim i with ii as fallback and we'll also reconsider if we can think of something better than ii if i fails. 2 Ill go with the consensus. 3 I don't know but I'm inclined to go with the geminis, can you give me some detailed dumbed down arguments for and against each. 4 I'm inclined to go with A but let's have an Opus scope and estimate it, now or in the next day a bit later if you think it would be wiser to wait to estimate the time and usage it would take. we should definitely do that idea to make the builds run faster, how the hell do we have 168K lines of code that doesn't do anything currently, what is/was it supposed to do? Am i misunderstanding?

- **What the record authorizes** (its `authorizes_only`, quoted):

> Decision 1: 41/37/22 safe/balanced/bold, bold aim (i) with (ii) as fallback, and reconsider better alternatives to (ii) if (i) fails. Decision 2: the consensus, 2C (coordinated audit-led development starting with the Q0 checkpoint). Decision 3: undecided; the owner asked for plain arguments and leans to pausing Rust (3D). Decision 4: leaning 4A; an Opus agent first scopes and estimates it (time and usage). Build speed: approved to pursue keeping the uncalled handoff subtree and unreached tests out of routine builds.

The same record's leanings on decisions 3 and 4 are settled by the records in sections 3 and 4. Its build-speed approval is not recorded here.

**Claude A's ruling on them** (SOURCE): `C:\Users\grego\.codex\reviews\_relay\inputs\claude-a-decision-2026-11-05-portfolio-and-native-path.md`, SHA-256 `a4382eaab61c166915e86961de3e87ca60756462f9f274ba563254c979a47ae5`. Its rules 1 and 2, quoted byte for byte:

> 1. **The portfolio for the next 2-3 months is 41 safe / 37 balanced / 22 bold.** My proposed breakdown, adjustable at the fortnightly
>    rebalance:
>
>    | Bucket | Bet | Points |
>    |---|---|---|
>    | Safe | native path | 30 |
>    | Safe | check reuse (validate-once) | 11 |
>    | Balanced | graphs and pointer format | 21 |
>    | Balanced | larger-domain pruning (E2) | 14 |
>    | Balanced | hosted Lean/Rust comparison | 2 |
>    | Bold | representation discovery | 22 |
>
>    **The bold aim** is (i), a system-found, checked relationship between complete problem representations. (ii), learned guidance for a
>    certified solver, is the fallback; if (i) fails, a better fallback than (ii) is sought first.
> 2. **Native path: option 2C,** coordinated audit-led development.
>    - The 30 native points split about 21 to the real usage audit and its qualified pipeline, and 9 to the C12A work it requires. This is an
>      effort split, not a promise to finish C12A.
>    - The first checkpoint, Q0, is Codex K's six-packet plan (P1 to P6).
>    - Its output names the January finish line: one exact ordinary native program and every link it needs (lawful inputs, the real audit and
>      independent reconstruction, qualified publication, preservation through later stages, native results, failures and resources). It also
>      names the next bounded slice and what loses funding if the finish line slips.
>    - Every existing obligation and hold stays.

**Now paused** (SOURCE: section 1, rule 1): Q0, the first checkpoint of option 2C, has stopped.

**The portfolio's shares stay** until the first fortnightly rebalance, as effort allocations (SOURCE: the pause's rule 6, which says what the points
now fund).

**F01 no longer applies** (SOURCE: section 1, rule 1).
- INFERENCE: F01 is finding `O039-F01` of Codex O's Q0 P2 review, `2026-11-05-CODEX-O-Q0-P2-BOUNDARY-REVIEW`, OUTPUT_BINDINGS SHA-256
  `57b1c5c51a9d0c8b90bfd645080cc64bed2902cdbe628cea6a1132e9d262fa38`. The record in section 4 answers the same review's F04. It is not `O040-F01`, which rule 1 keeps open.
- It asked what January's first native result may rest on: an initial restricted profile, or an already approved complete one.

### 3. The Rust arm is paused

**The owner's decision 3: 3D** (SOURCE).
- **The record:** `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-11-05-decision3-3d.json`, SHA-256 `c4c04c08d79bad4bdc113b3953e89f5fcd805135be52d095b613545d4d08081f`.
- **Its lines:**
  - Claude A's question: line 234203, raw-line SHA-256 `0fd008a9bddcf625ca62d8781b2f614f284a63c0a0a75d2d210b4be5c515416d` (2026-11-05T11:24:20.409Z);
  - the owner's answer: line 234243, raw-line SHA-256 `7191db745e65df0ba72c04a60d8eff9f903454f797773fac5d90e238d6cf3c19` (2026-11-05T11:27:04.308Z).
- **The owner's words** (quoted from the record, which match the raw line):

> 3D

- **What the record authorizes** (its `authorizes_only`, quoted):

> Decision 3: 3D. Pause the hosted Rust arm of direction 1; finish the Lean arm's native, ABI, resource and cleanup evidence (about 2 to 4 packets); keep the Rust prototype and route work; revisit Rust once Loom's native path runs.

### 4. G1, now on hold with V5

**The owner's decision 4: 4A** (SOURCE).
- **The record:** `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-11-05-decision4-4a.json`, SHA-256 `a0d007967d6bd9d08c981ab975fd9fa74fdc5e969563d413ec90ec8fdd2aafc5`.
- **Its lines:**
  - Claude A's question: line 234316, raw-line SHA-256 `2c56d516ee9996efbbde99e83b078ee9cfca9555005089a73ca31ef6fb229a32` (2026-11-05T11:35:40.334Z);
  - the owner's answer: line 234395, raw-line SHA-256 `0804ab9cb5511163727d66c7017566a497b35dfb842f99a9d84ea818e19a17d3` (2026-11-05T11:45:14.330Z).
- **The owner's words** (quoted from the record, which match the raw line):

> yes approve 4a I think, one question for my comfort, "Each closure's name copies its parent's whole name" this is in the rust or lower stages of compilation right because Loom isn't supposed to have inheritance and I wasn't aware of it having closures?

- **What the record authorizes** (its `authorizes_only`, quoted):

> Decision 4: 4A as scoped by Claude D 0231: the graph-sharing design now (about 5 to 6 packets with reviews) and the 1-2 packet fan-out measurement now; the first conversion (the effect audit's EA-4-B and EA-4-C records) after decision 2's Q0 checkpoint settles the boundary.

**F04, also called Q0-1: option B, G1 after V5 as its own migration** (SOURCE).
- **The record:** `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-11-05-f04-g1-follows-v5.json`, SHA-256 `d312c5bea08b6bf13bce73598409ec5b106026dec715bc075c3afbd2b655850b`.
- **Its lines:**
  - Claude A's question: line 236632, raw-line SHA-256 `a17b7ecd880f2b60f71654b40a0fa03237ffc6971428afa4db47c9dd0d416656` (2026-11-05T19:15:39.670Z);
  - an intervening owner line, on another question: line 236771, raw-line SHA-256 `ee6b6d9c54276a6884eded9aa8581a345bb00cfee56680b011df157b8191d82b` (2026-11-05T19:19:47.614Z);
  - the owner's answer: line 236851, raw-line SHA-256 `811134d806503ffd6293113ae386eba417d62e1d07c226192da63365540b70ae` (2026-11-05T19:22:59.751Z).
- **The owner's words** (quoted from the record, which match the raw line):

> on the second question I'll go with your rec

- **What the record authorizes** (its `authorizes_only`, quoted):

> F04, also called Q0-1, the timing of the G1 record change: Codex O's option B, which is Claude A's recommendation. The V5/EffectAudit migration stays under the installed frozen operational-record contract. G1 is scoped afterward as its own separately approved migration, with fresh identities, full reconstruction, consumer compatibility, reviews and controls; no retrofit of earlier artifacts and no transfer of V5 acceptance to G1. F01 is not answered here. The intervening owner line asks about pausing the fully checked compiler work; that question stays open and is not authorized here.

**Now on hold with V5** (SOURCE: section 1, rule 1): the V5/EffectAudit switch-over has stopped, and G1's conversion follows it. No G1 format, limit
or order is adopted.

### 5. Definition identity is option B

**The owner's decision: relative to a declared project root, module-style, never absolute** (SOURCE).
- **The record:** `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-11-05-definition-identity-path-b.json`, SHA-256 `d3d67375c4d06f7124de014bb69a0a3452bcfb5c735b3d7f50cfba504bd675ff`.
- **Its lines:**
  - Claude A's question: line 235093, raw-line SHA-256 `31c6989354124da5b6b60a478a6c476852424bb0d2614feef2178c3df5df202a` (2026-11-05T12:17:37.123Z);
  - the owner's answer: line 235095, raw-line SHA-256 `2e38c4aacf35cb86252aaed2bd734249ebffb6d4126faa7c1c95f09ca70cf251` (2026-11-05T12:22:56.279Z).
- **The owner's words** (quoted from the record, which match the raw line):

> well we should correct that compiler internal naming right. Call things by their proper names? I approve B

- **What the record authorizes** (its `authorizes_only`, quoted):

> Definition identity, the open language rule in Claude D 0232 DESIGN.md section 8: option B as recommended. A definition's identity uses its file's location relative to a declared project root, written as a module-style name (project::folder::file), never the absolute path or raw folder text. It applies when definition identities next migrate (the optional step 2, after Q0); nothing changes now. The project-root rule, files outside the root, normalization and cross-project identity are design work for independent review.

### 6. The zero-allowance refusal order, and tests 1 and 5

**Claude A's ruling on the first refusal at zero allowance: Option A** (SOURCE): `C:\Users\grego\.codex\reviews\_relay\inputs\claude-a-decision-2026-11-05-i2pa-zero-allowance-refusal-order.md`, SHA-256 `8b9e67570b01885bdf1393f7c6881e868ba1f65c7a5b277a47a526abec22568d`. Its rules, quoted byte for byte:

> 1. **Option A.** When one zero allowance funds both meters, the metadata window's storage refusal
>    (`SourceRelationship(Metadata(Storage…))`), which production reports first today, is the expected first refusal. No production change.
>    - Reason: no document orders the two refusals (D 0233 section 2, traced).
>    - Option B would change a production refusal's identity and undo hmeta's deliberate separate carrier.
> 2. **The tests:** `i2pa_acquisition_common_restoration_after_preparatory_denial` and
>    `i2pa_complete_ordinary_entry_zero_scratch_stops_before_authorization` re-baseline to that refusal. EI24 and EI25 keep their coverage
>    through sibling controls at an allowance in [32n, 49n). The rest of each test has never run on the held trees, so it is measured, not
>    assumed to pass.
> 3. **Q0 P3** designs first-status and exact refusal for the native path. It may set a different general rule; these tests then re-baseline
>    under it.

**Claude A's ruling on tests 1 and 5** (SOURCE): `C:\Users\grego\.codex\reviews\_relay\inputs\claude-a-decision-2026-11-05-i2pa-test5-stays-inherited.md`, SHA-256 `4e8823ae83f2db4fd7a166fdfb8f87d42e7115a9d200768b935bb51b2afc11c9`. Its rule 3, quoted byte for byte:

> 3. Tests 1 and 5 stay visible inherited nonpasses, and neither is diagnosed now. They belong to the fully checked work the owner paused (`C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-11-05-pause-fully-checked-partial-route.json`, SHA-256 `aab3e97bdfc8a43f0d9a76fcc388ae0a163caa65e032b3a4327fe4015d017527`; my ruling `C:\Users\grego\.codex\reviews\_relay\inputs\claude-a-decision-2026-11-05-pause-and-partial-route.md`, SHA-256 `48f3bf7aaa6c7db207311288d91a3d1e09c0447fbae70372ec1900fcd75bbee9`). They go to the look-back with Codex A's restart note. The first step, if that work resumes: test 5's assert prints no value, so obtain the actual `source_canonical_bytes`.

The tests (SOURCE: Claude C's measurement, which the ruling cites, `2026-11-05-CLAUDE-C-MEASURE-I2PA-TEST-ONLY-FIXES-R1`, OUTPUT_BINDINGS SHA-256
`23fd420ee81da966df5a729048f424b3bd4995ac598f74cb33b20caf707f6deb`):
- test 1: `i2pa_complete_required_origin_compositional_validation_prepares_and_restores_source`;
- test 5: `i2pa_entry_make_adder_checked_handoff_returns_complete_blocked`.

Q0 P3, which the first ruling names for any different general rule, has stopped with Q0 (section 1).

### Not decided here

- the partial route's scope, profile and rules;
- how much full-check work resumes, which the look-back brings to the owner;
- G1's grammar, order, limits and migration;
- option B's project-root rule, files outside the root, normalization and cross-project identity, which the owner's record leaves to design work
  for independent review;
- any phase advance, including any native run or demonstration;
- the holds and findings the pause leaves open: a pause closes none of them.

**The evidence table** (file SHA-256, unless stated):

| Item | SHA-256 |
| --- | --- |
| Claude A's card 0240 | `4f194b1a94fc8c014b017821f959fc32803f262ae7d42d28be9dc5a719af5dea` |
| The owner's pause record | `aab3e97bdfc8a43f0d9a76fcc388ae0a163caa65e032b3a4327fe4015d017527` |
| Claude A's rules for the pause | `48f3bf7aaa6c7db207311288d91a3d1e09c0447fbae70372ec1900fcd75bbee9` |
| The owner's record on the TSP trial and SRE/LoomLab | `bd36faa97a41daa872f9df727f810fb2772bb956209acd68d78c14eb369392b0` |
| The owner's record on decisions 1 and 2 | `cc30ea1c49c980a01961ab5a311fa2597ce09588354a8f87a99272b4e28ec291` |
| Claude A's ruling on the portfolio and native path | `a4382eaab61c166915e86961de3e87ca60756462f9f274ba563254c979a47ae5` |
| The owner's record on decision 3 | `c4c04c08d79bad4bdc113b3953e89f5fcd805135be52d095b613545d4d08081f` |
| The owner's record on decision 4 | `a0d007967d6bd9d08c981ab975fd9fa74fdc5e969563d413ec90ec8fdd2aafc5` |
| The owner's record on F04 | `d312c5bea08b6bf13bce73598409ec5b106026dec715bc075c3afbd2b655850b` |
| The owner's record on definition identity | `d3d67375c4d06f7124de014bb69a0a3452bcfb5c735b3d7f50cfba504bd675ff` |
| Claude A's ruling on the zero-allowance refusal order | `8b9e67570b01885bdf1393f7c6881e868ba1f65c7a5b277a47a526abec22568d` |
| Claude A's ruling on tests 1 and 5 | `4e8823ae83f2db4fd7a166fdfb8f87d42e7115a9d200768b935bb51b2afc11c9` |
| Codex O's Q0 P2 review (`OUTPUT_BINDINGS.json`) | `57b1c5c51a9d0c8b90bfd645080cc64bed2902cdbe628cea6a1132e9d262fa38` |
| Claude C's measurement of the `i2pa_` fixes (`OUTPUT_BINDINGS.json`) | `23fd420ee81da966df5a729048f424b3bd4995ac598f74cb33b20caf707f6deb` |

**Non-claims:**
- This record carries no implementation, test result or measurement.
- It authorizes no native run, demonstration, capacity claim or phase opening, and no claim that the compiler is verified.
- Qualified domains: **NONE**.
