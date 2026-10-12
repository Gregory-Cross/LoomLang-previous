# S2 staging, loop contract and L1 start: owner decisions — 2026-10-12

**SOURCE — verified owner selections; documentary installation package under Claude A card 0002, prepared by Claude F.** On 2026-10-12 the owner selected four decisions that this record installs: accept the five loop design directions; stage S2 like S1, as S2a (Interpreter) then S2b (native); install the reviewed loop contract into the store lane; and start L1 authoring now as an exception to "loops wait for accepted S2".

These decisions adopt bounded documentary rules and one authoring exception. They accept no implementation, execute no control, close no S2, no-loop or loop resource fit and advance no compiler phase. The staging amendment and the loop contract retain their exact reviewed bytes; this dated record supplies their adoption and installation disposition. Existing base contract bytes, pins and ordinary limits stay unchanged.

## Authority and exact words

**SOURCE.** Session `05db4389-6c9f-4205-80ce-f7b1bc844d93`, original log `C:\Users\grego\.claude\projects\C--Users-grego-Loom-release-repair\05db4389-6c9f-4205-80ce-f7b1bc844d93.jsonl`. Two extractions:

- `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-10-12-loops-q1-q5-codex-c-fresh-thread.jsonl`, whole-file SHA-256 **be116f17df1d7cc512da57aad896648b87bea6b863bf11f16dd7b9e2c04d8324**;
- `C:\Users\grego\.codex\reviews\_relay\inputs\owner-record-2026-10-12-s2-staging-loop-install-l1-start.jsonl`, whole-file SHA-256 **efccc7202b929055faac6cdad32a63de08586788c88dc3dee76daec1df6580c4**.

Every extraction row equals its original physical line byte for byte. Only the owner answers are authority; the assistant questions supply the selected options' context. Roles, session, parent/source UUIDs and tool-use/tool-result IDs were checked, and neither answer carries an annotation.

| Original line | Role / association | Raw-line SHA-256, excluding only the terminator |
| --- | --- | --- |
| 68740 | Loop question; assistant UUID `8d3ba730-fecf-4e7e-92ab-af439007d977`; tool `toolu_0192sVZGqxWS3QeDpyqRvTg8` | `5fc6359ade14ccb90818d284c6dfe69a00369cb365a9bb1205de0c33c9e22213` |
| 68741 | **Owner answer**; UUID `4aaaa333-a206-4e86-ba8e-d2796315ec14`; matching parent/source assistant and tool-result ID; `2026-10-12T18:43:51.238Z` (13:43:51 CDT) | `ed8fc6a7fd4fd501bd7b060452b6f1752a3639048fb80c578671e3475847efa7` |
| 69282 | Staging, install and L1 question group; assistant UUID `0d98e8f5-6484-4860-bf5b-1fa425db359d`; tool `toolu_0159UPpnezVM49i7D4Q9QfzN` | `0eafc2ece617b6909eb90c10f37f0adfa3750062d509622be1688acf4cb0c7e9` |
| 69283 | **Owner answer**; UUID `3db83ac0-54b5-42cf-98d4-16df05a273d0`; matching parent/source assistant and tool-result ID; `2026-10-12T21:26:28.092Z` (16:26:28 CDT) | `bcdeff9a108dd468a65670fb12abfafeb154874286f38e8076aa60f1459734e2` |

The loop contract's own authority note also cites line 68741 including its LF terminator, `92bdc9e497b6d08376d05fcd5c15a462a342cd7110fc8340895742a2626bda0f`; both values bind the same row.

| Decision | Exact question | Exact answer | Selected description |
| --- | --- | --- | --- |
| 1 | Loops are the next store step after S2. Claude C's contract and Codex D's review both recommend yes on five design choices: (1) fuel is an ordinary number the program counts down, with no new loop syntax; (2) the first loops create no new storage, closures or `let`, but can still read, write, compute and branch; (3) the complete loop result is fixed on the private store route first, leaving the ordinary route unchanged for now; (4) Interpreter loops come first, then native; (5) the first pause-and-resume checks happen inside one run, and saved tickets across runs come later. Accept all five? | **Accept all five (Recommended)** | An author then revises the loop contract for Codex D's 6 findings, followed by a review. Loop work can start right after S2. |
| 2 | S2a, the store's read/write/import step, works fully in the Interpreter. The tests are green and the code reviews are closed. One small ordering fix (R8) and its paperwork are still finishing. The native half, S2b, is being written. For S1 you approved committing the Interpreter half first and marking S1 'partial' until native landed. Should S2 follow the same two-step rule? | **Yes, like S1a (Recommended)** | Add the reviewed two-step text to the brief. Once R8 and its checks close, commit S2a as an Interpreter milestone, with S2 marked PARTIAL until S2b lands. |
| 3 | The loop contract now includes your five answers and has passed two independent reviews. Should it be installed into the store-lane brief, so that loop code is built and reviewed against it, as H1-NL1 was? | **Install it (Recommended)** | Claude B commits the reviewed contract text as a docs change, with your decision recorded. |
| 4 | Should Claude C (the loop contract's original author) start writing L1, the first Interpreter loops, now? That would be an exception to 'loops wait for accepted S2', like your earlier 'start S2 code now'. Demo 1's comb-finder needs one bounded loop, so this is on the demo's critical path. | **Yes, start L1 now (Recommended)** | Claude C writes an outside L1 patch on the S2a postimages; it gets reviewed and is applied only after S2 is accepted. |

No extra annotation was attached to these selections. The other question in rows 68740/68741, a fresh Codex C thread, is operational and is not adopted or restated by this repository record.

## 1. The five loop directions are accepted

**SOURCE.** The owner accepted all five directions on which the loop contract rests. The contract's section 9 restates them; that restatement was reviewed as faithful by C0215.

| Direction | Owner's exact words | Contract section 9 restatement |
| --- | --- | --- |
| Q1 fuel role | "fuel is an ordinary number the program counts down, with no new loop syntax" | Ordinary program state counted down by the program; no new syntax |
| Q2 first steps | "the first loops create no new storage, closures or `let`, but can still read, write, compute and branch" | No new storage, closures or `let`; read/write/calculate/branch allowed; generated plan proof still required |
| Q3 complete results | "the complete loop result is fixed on the private store route first, leaving the ordinary route unchanged for now" | Private route first; ordinary lowerer unchanged |
| Q4 staging | "Interpreter loops come first, then native" | Interpreter first, then separately qualified native |
| Q5 continuation | "the first pause-and-resume checks happen inside one run, and saved tickets across runs come later" | Bounded driver inside one Loom invocation; saved images/one-use cross-invocation tickets later H1 |

The selected description added "Loop work can start right after S2"; decision 4 below grants the narrower authoring exception.

## 2. S2a/S2b staging is adopted

**SOURCE — what changes.** Codex A's A0210 amendment `S2_STAGING_AMENDMENT.md` is inserted verbatim as the subsection "S2a / S2b staging" at the end of STORE-LANE-S2, exactly as `S2_STAGING.patch` inserts it. Its label "PROPOSED — effective only after recorded owner adoption and verified installation" is retained: this record is the recorded adoption, and installation completes with the docs commit, the policy pin update and a fresh context receipt. No amendment byte changes. Codex C's C0216 review found one Low finding, C216-01, on the heading of A0210's draft owner question only; the owner was asked Claude A's neutral question quoted above, and no amendment byte depends on that heading.

**SOURCE — what the staging means.** S2a (Interpreter) and S2b (native) partition evidence and scheduling within the retained full-S2 scope. A separately completed and independently reviewed S2a may be reported and committed as an **S2a Interpreter milestone**; overall S2 stays **PARTIAL** until S2b and every common completion and acceptance obligation close. No Interpreter-only result is accepted full S2. The restricted S2a class, the nine retained non-claims NC01–NC09, the prepared-bound policy and every author, writer, review, preimage, preservation and H01 gate remain.

**SOURCE — what stays open.** The selected description ties the S2a commit to R8 and its checks closing; this record does not claim that they have closed. S2a milestone credit still needs the applicable current final candidate and commit rule, independently accepted qualified domains, exact writer preimages and nonzero compiled selections. D0160 remains conditional R6 context and is not retargeted to a later revision. An S2a milestone opens neither H1, loops, native S2 application or execution, nor the no-loop native result.

## 3. The loop contract is installed

**SOURCE — what changes.** `docs/compiler/loops/P0_L_CONTRACT_V1.md` is Codex D's D0163 `L_SLICE_R2.md`, installed byte for byte, and the brief gains the pointer section STORE-LANE-LOOPS. The path follows `docs/compiler/host/H1_NL1_CONTRACT_V1.md`: a topic directory and a versioned contract file named after the scope identifier P0-L-v1. The installed bytes keep their reviewed title, which still reads "— R1" because R2 replaced only the LF-SCAN continuation, their R1/R2 change markers and their historical PROPOSED labels; this record supplies the installation disposition without rewriting them. The 62-ID `CONTROL_CATALOGUE_R2.json` stays an external reviewed companion bound below; it is not installed and is not authority.

**SOURCE — review history.** Codex C's C0215 review of R1 closed the six earlier D154 paper repairs, found all five owner answers faithful and raised one Medium finding, C215-01, on the LF-SCAN pre-write order. D0163's R2 replaced only that continuation, and C0217's independent delta review closed C215-01 with no new finding. These are paper dispositions, not runs or implementation acceptance.

**SOURCE — what stays held.** Every stop in the contract's section 8 still governs implementation and profile admission, as the brief's STORE-LANE-LOOPS section repeats. All 62 controls are NOT RUN, every implementation binding stays HELD, and native SPIN is never run. Source fuel stays distinct from Interpreter instruction exhaustion; lab and default step and depth limits are unchanged. No termination, H1, probe, Foundation, UL/pipeline, production or phase claim follows.

## 4. L1 authoring starts now, as an exception

**SOURCE — what it permits.** Claude C writes an outside L1 patch on the S2a postimages, and it is independently reviewed, before S2 is accepted. This is an exception to "loops wait for accepted S2", like the 2026-10-11 evening "start S2 code now" exception.

**SOURCE — what it does not permit.** The patch "is applied only after S2 is accepted". The exception supplies no application, build, execution, writer dispatch, commit or acceptance, and it waives none of the contract's section 8 stops.

**INFERENCE — when "S2 is accepted".** The adopted staging text says that an S2a milestone opens neither H1 nor loops, and that no Interpreter-only result is accepted full S2. Read with the owner's words, L1 application waits for accepted S2, which an S2a Interpreter milestone alone does not supply. Applying L1 after S2a but before S2b would need a further owner decision; this record makes none.

## The exact documentary subjects

| Subject | SHA-256 / disposition |
| --- | --- |
| A0210 HANDOFF / OUTPUT_BINDINGS | `a45983614e2f6a619e74a15d231d6fe75c145d4c96c1fe68766d802a57b8db6e` / `239546a739f499e1d194e33816c01c4246b558d45a99462ff52b2d65d3c48491` |
| A0210 `S2_STAGING_AMENDMENT.md`, inserted verbatim | `2fe37dd093fd2272209a5c8f6c356c0899311a41ca63834ddcd09d04ddf56fb4` |
| A0210 `S2_STAGING.patch`, brief `a8e48236` to `51684d89` | `9aa4190bff8656fe90c83febf1f49b7945423a3cf4fa01d3a6e57ee80b415919` |
| A0210 `INSTALL_NOTES.md` | `ce3049ffee64493ef88dc4ce917aa3ddbfd04db16d39bac974e59ca96a4c5166` |
| C0216 HANDOFF / OUTPUT_BINDINGS; owner-question heading only (C216-01, Low) | `4f39a56eab104a8de8652c73a0772b1d105078a5b344bf3ef0b834e23b55012b` / `96c06905be30fe5016f0c4522a77ba6a78498d30f3a2183efd1a9801d425207c` |
| D0163 `L_SLICE_R2.md`, installed as `P0_L_CONTRACT_V1.md` | `dc28474eb3f416757682875ab6176b78aaee1010497f1966033190bf8be5403a` |
| D0163 `CONTROL_CATALOGUE_R2.json`, external companion | `600147f2aecbe845b942fb8f8d70d84a686a1f5fe152e9c84557001e5fd47b71` |
| D0163 HANDOFF / OUTPUT_BINDINGS | `472f842e8353b6e92e06c81aeec1d476477ecba5f97b72a6e0cceaf559cff290` / `cceff047d46a5445946efc002a00592da9d3d94a15016da22a718dd4b276c01b` |
| C0215 HANDOFF / OUTPUT_BINDINGS; REVISIONS REQUIRED (C215-01, Medium) | `7c4c569a744ee2eefa600a2a33e8bf4507a51f6e450a08ba8c3b922eee23cef2` / `08ac79395541c8534bf22e21983dde3a9fae528d301be8104d6f92e69017cd07` |
| C0217 HANDOFF / OUTPUT_BINDINGS; CLOSED, C215-01 closed, no new finding | `dfb8a5ea531448108a0b329e4025b5be518118628fb18dfbe106e82360771edf` / `dc619d2293c5190ea27c03e52cd4a57fa0a02832f33fc90f941ca60d92dd9673` |
| Active brief preimage at HEAD `058977782ce85d706a7673e6b0504831e24565cf` | `a8e482366e5d03db0711ca3444152ca79659fac17efc20bf6c0cee310a9ec5df` |
| Active brief documentary postimage | `ccc03e1c321ecf9e95465b51a2bfe640b01445408a041fc05cd6c45a618f40fd` |
| Machine-policy preimage | `fb63450b3ce2840106e2cde1016967bc127fae1c6130871b21a7d1dc2662b603` |

The reviews are bounded paper dispositions, not native tests or full resource fit. An independent exactness review of this combined package follows before Claude B applies it. Installation and context evidence is kept externally; neither its digest nor this record's own digest is inserted into its subject bytes.

## What these decisions do not change

- No code, Cargo.lock, manifest/feature, GNU baseline, base target/semantic/Runtime-FFI contract or ordinary compiler limit/default change.
- No S2a/S2b/full-S2, no-loop, loop or H1 implementation acceptance, run, capacity proof, freeze or compiler phase advance.
- No change to S1's exact policies and oracles, the prepared-bound policy, the H1-NL1 documents or H1-NL1's loop-free scope.
- No new loop syntax, no storage, closures or `let` in the first loop steps, no cross-invocation tickets and no wider captures; those remain separate future choices.
- No weakening of store cleanup, historical native assertions or historical nonpasses; missing observation is never zero.

## Verification and installation boundary

| Action / evidence | Status |
| --- | --- |
| Owner records, original raw-line equality and role/session/parent/tool joins | Verified documentary evidence |
| C0216 for the staging amendment; C0215, D0163 and C0217 for the loop contract | Paper dispositions as stated |
| Independent exactness review of this combined package | Pending; no self-approval |
| Three documentary paths committed by Claude B | Pending at author delivery |
| Machine-policy postimage applied by Claude A after that commit | Pending at author delivery |
| Fresh store-specific context receipt on the completed installation | NOT RUN at author delivery |
| S2a/S2b, no-loop, L1/L2 and H1 implementation, execution and resource closure | NOT RUN / OPEN |

The owner selections authorize the adoption, the installation and the authoring exception. Coordination state, dispatch cards, dates, filenames and assistant-authored summaries supply no additional semantic or execution authority. Earlier decision records retain their exact bytes.
