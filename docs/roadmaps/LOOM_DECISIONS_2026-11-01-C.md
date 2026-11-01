# Loom decisions — 2026-11-01 (C)

## D1101-H1 — decided by the owner: H1 stays, and correlated sound hand-built indirect calls are a named exception to D31-MS1's preservation of sound hand-built LIR

SOURCE — On 2026-11-01 Claude A routed the owner's answer on D1101-H1 to Claude D (card 0181). Decision record IV
(`LOOM_DECISIONS_2026-11-01.md`) recorded D1101-H1 without deciding it, because reducing D31-MS1's explicit preservation of sound hand-built LIR is
the owner's choice. Claude D records the owner's decision below as the repository writer, who records semantic decisions (the owner's decision of
2026-10-28; AGENTS.md). D29-MS1, D1, D31-MS1, D31-H1 and D1101-MS1 to MS6 stand, except for the one exception named here. This record changes
no code and does not change what ordinary compilation accepts. It adopts no new capability, admission or phase.

**The owner's decision** (SOURCE: the owner record `owner-record-2026-11-01-decisions-h1-o6-o2-codex-c.jsonl`, SHA-256
`da57a691559ea8b336ad049bd5b01b9e726f588aeb1a4c53e157d4866dc10ec0`; session `05db4389-6c9f-4205-80ce-f7b1bc844d93`, question line 200810
(raw-line SHA-256 `ed6231e19e223258ab34d6eac4b130ee9c3c0d86bf57ee561057331269b212ad`) and answer line 200811 (raw-line SHA-256
`3a9b6ae31e657a752d02c6e0c660b2b368402d9cef0729c4aa2ae49b78e58e2b`, 2026-11-01T20:13:12.544Z), both recomputed by Claude D from the
transcript's bytes):
- **The question:** "H1: how should we handle safe hand-written programs that the indirect-call check refuses?"
- **The answer: "Name an exception".** Its stated meaning: "Keep the simple check; record that this narrow hand-written class is outside the
  preservation promise. No work now; compiler-produced programs are unaffected."
- **Not chosen: "Smarter check"** ("Keep the full promise and have the team design and review a branch-aware analysis").

**1. H1 stays as committed.** Nothing in the validator changes.
- SOURCE (`mainline/w1-fnd` at `890ac3a`): `validate_indirect_sum_target` (`src/lir/validator.rs:982-1079`) walks back from the
  `CallIndirect` callee through block parameters, following the argument at the parameter's index on every `Jump`, both `Branch` edges, and
  every `Switch` arm and default, with a visited set over existing values. At each reached `FunctionRef` it compares the target's complete
  `AbiSignature` with the selected one whenever either has sum groups, and refuses on inequality with `IndirectSumGroupTargetMismatch`.
- SOURCE: the walk has no path predicate, dominance or feasibility filter. Opaque origins (entry parameters with no traced incoming target,
  `LoadCapture`, aliases and other instruction results) are not followed.
- SOURCE: between Codex J's export `b78140f` and `890ac3a`, `src/lir/validator.rs` changed only in four test fixtures, which add
  `custody_profile: None`. The function and its line range are unchanged.
- INFERENCE: since T1 (`9a6ae6f`), the complete `AbiSignature` that H1 compares also carries the custody profile, which is absent for every
  existing producer. So H1's comparison is unchanged for every program today.

**2. The named exception.** D31-MS1's preservation clause covers "every function the lowerer produces from accepted source, and every
hand-built LIR that is sound under these rules". By the owner's decision, that clause **does not cover** the following class, which H1 refuses:
- **The class:** hand-built LIR with a `CallIndirect` where both of these hold:
  - H1's walk reaches, along some syntactic path through block parameters, a `FunctionRef` whose complete ABI differs from the call's selected
    ABI, and either ABI has sum groups;
  - that origin cannot reach the call on any feasible execution, because the choice of target and the choice of call are correlated.
- **The example:** Codex J's twelve-block witness (`witness/H1_CORRELATED_WITNESS.rs`, SHA-256
  `ea6833d540f2a39034c8d4668d88c00c3bc1b6d0b7dc4c8a740844847f694a89`). An immutable Bool `c` chooses `FunctionRef A` or `FunctionRef B`, which
  join in one parameter `p`. The same `c` then selects `CallIndirect p ABI_A` or `CallIndirect p ABI_B`. A is `(I64+Unit)->(I64+Unit)` and B is
  `(Unit+I64)->(Unit+I64)`: equal flat lanes, different sum descriptors. INFERENCE (Codex J; confirmed by Codex F): it is sound on every
  feasible execution, and H1 refuses it.
- **The equivalent correlated forms are in the class too** (INFERENCE, J's brief and F's review): a copied predicate; a negated predicate with
  reversed successors; `Switch` routing; and an invariant preserved through a loop. In each, the known-target origin graph stays visible to H1's
  walk. Each such program is in the class only if its own exact value, path or invariant argument shows it sound. Not every copy, negation or
  loop is sound.
- **What the exception does not cover:**
  - **Unsafe programs.** An uncorrelated or swapped call, where a mismatching target can reach the call on a feasible execution, stays an
    intended refusal, and its controls stay.
  - **Direct mismatches,** where the callee is a `FunctionRef` result with a different complete ABI. SOURCE (J's brief): these were
    refused before H1. They are not sound.
  - **Lowered programs.** Every program the lowerer produces from accepted source stays fully preserved (section 3).
  - **Anything H1 does not refuse,** which needs no exception: an opaque-origin callee, including a callee copied through an alias that stops
    the walk (F's note); a heterogeneous join that is never called at an applicable site; and calls where both ABIs have no sum groups.
  - **Any other check.** The exception covers only H1's syntactic-origin refusal. It removes nothing from any other validator rule, the
    ownership contract or D31-MS1 Q1–Q4.
  - **Acceptance.** The exception makes no program acceptable. It only records that H1's refusal of this class is not a preservation failure.

**3. What stays.**
- Every program the lowerer produces from accepted source remains preserved. INFERENCE (D31-H1): the lowerer interns a callable's ABI through
  its declared semantic protocol (`ssa_lowerer.rs:870-897`), so a single lowered SSA value never joins callables of different sum contracts.
  That is an inference from the declared protocol identity, not a whole-lowerer proof.
- **Stop rule:** a measured, newly refused lowered program still stops the work and goes to Claude A. It is a preservation conflict, never a
  reason to widen or narrow H1 silently.
- Unsafe uncorrelated and swapped calls, and the one-origin forwarded mismatch, remain intended refusals.
- Unchecked base behavior is not restored.

**4. The controls.** J's witness becomes a **documented intended refusal**: it is sound, and H1 refuses it by design under this exception.
PROPOSED: a later test, written by a Claude author on its own card, adds the witness as that refusal and asserts `IndirectSumGroupTargetMismatch`
at its calls. That test is not part of this record, and none accompanies it. It must not bypass H1, and it must not delete or weaken the
unsafe controls.

**5. The interim rule in record IV is replaced.** Record IV marked preservation of sound hand-built LIR as **unresolved** pending this
choice. With this decision, the H1 conflict is resolved by the named exception. INFERENCE: this removes D1101-H1 as a block on a future
"P7 preservation complete" claim. It does not make that claim, which still needs all of P7's own evidence (D1101-MS3).

**What is not decided.**
- A future reviewed correlation analysis (a branch-aware or path-sensitive check), or any other relaxation of H1, would need a new owner
  decision. The owner did not choose "Smarter check".
- A runtime identity check and join-time equality stay not adopted (D31-H1's options 4 and 5).

**Codex F's NB-01** concerns the source attribution of evidence timing in J's inventory, which record IV applied in D1101-MS3. It does not
bear on H1's semantics. This record follows it by citing the governing sources directly: the owner record, D31-MS1 and D31-H1, and the
validator source at `890ac3a`.

**The evidence table** (OUTPUT_BINDINGS SHA-256, unless stated):

| Item | SHA-256 |
| --- | --- |
| Claude A's card 0181 (file) | `029b5ef85f0ca259c207a002a83b07f7f8ad89aaf0a9cac02facc5ebdb002f31` |
| The owner record (file) | `da57a691559ea8b336ad049bd5b01b9e726f588aeb1a4c53e157d4866dc10ec0` |
| Codex J's contract disposition brief | `6a216af917217fa01b9635eb39c94bea43f56cd6dbd8849dff2afe054d285883` |
| Codex F's assessment (CONCUR WITH NOTES; NB-01) | `5417b7230822cc3a49651f1fbab9e61c8dbbf5f26f72ebb8618eb5025091b464` |
| Claude D's decision record IV (D1101-H1 recorded) | `d0d0cf7b01c0c9c87f9861bcf846182830462c9088319f66896d1c5571f53935` |
| Claude D's decision record V | `d105f3e864473cdf53b4d3cba75a1a487a4863bbdabbd2b672341d44c6735d9b` |
| Claude D's decision record III (D31-MS1, D31-H1) | `659cce4eea55331c3f6148328c885e92fc37d28b1789f5bf9d4cc233d59f6ae4` |
| Claude D's K3b commit (HEAD `890ac3a`) | `5444517875926d661b34f89385379daebd2527a188358d6b1cb0197b503b5cb0` |

**Non-claims:**
- No implementation, test or measurement accompanies this record. The witness test is PROPOSED and NOT RUN.
- The witness's soundness is J's and F's source-based INFERENCE; no Rust validator or engine run is claimed.
- The owner's other answers in the same record (O-6, O-2, Codex C) are outside this record.
- No lowerer gate, admission, phase, capacity claim or host-visible contract changes.
- Qualified domains: **NONE**.
