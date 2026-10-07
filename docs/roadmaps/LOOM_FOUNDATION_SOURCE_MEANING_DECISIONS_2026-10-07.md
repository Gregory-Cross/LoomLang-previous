# Foundation source and meaning decisions — 2026-10-07

**Recorded owner intent. This document proposal awaits independent review. All proposed compiler, ownership, target and execution controls are NOT RUN.**

## Decision and authority

**SOURCE — owner selection.** On 2026-10-07 at 05:40:00.490 UTC, the owner selected **“Chats' refined set (Recommended)”** in the question answering the Foundation brief R1. The selected option reads:

> 1A plus the named LoomLab combination, including the 2-then-3-steps check; 2A with explicit disposal permission; 3B (call both copies, giving 8 and 15, plus failure variations); 4A; 5A now, with reusing one function by borrowing as the first later extension.

The answer is in session `05db4389-6c9f-4205-80ce-f7b1bc844d93`, original line 38649, following the question at line 38648. Its raw-line SHA-256, excluding the line terminator, is `441e3fd4752808dcc6e97cc267f96932031ef651fca6382a53268b64f3d8b9ac`. The three-record extraction `owner-record-2026-10-07-claude-a-lines-38623-38648-38649.jsonl` has SHA-256 `5fd2f27e143e3ca4d107403f70dffcd24e72b4d173d88b3f1adb3fbc3e8f2e92`.

The owner's selection supplies authority. The two pasted web chats are unreviewed wording input for the selected refinements. The earlier brief's recommendations were unselected; this answer selects 3B instead of its recommended 3A. The G3 data and size plan supplies the proposed representation to which the named LoomLab combination must be bound.

**SOURCE — bound planning inputs.** Foundation brief R1: `2026-10-06-CODEX-D-FOUNDATION-PROFILE-OWNER-BRIEF-R1`, HANDOFF SHA-256 `6ba5ee7fe2b330be12cbc77c384ac89806fd1b672489ad64dfea268338b792a2`. G3 data and size plan: `2026-10-06-CODEX-A-G3-DATA-SIZE-PLAN`, HANDOFF SHA-256 `d53a18dcc14696a7125a759ddf967bd8f6c98f932f201b438b3f0f3c229f4a0c`. Neither planning input is execution evidence.

## 1. 1A plus the named LoomLab execution combination

**SOURCE — selected intent.** Retain the twelve selected program groups and eight coverage families in their described contexts: arithmetic and whole products, direct calls and composition, sequential locals and selected branches, the five chosen recursion and partial-call examples, and the calculator, factory and copying examples. Add the named LoomLab combination: a bounded program receives task data and explicit finite state, inspects that state, constructs its next state, branches, calls direct helpers, and returns state with a bounded progress or terminal report.

**PROPOSED — representation binding.** Match G3's fixed finite products and checked I64 scalar encodings, with the actual field or bounded indexed access needed by its state. The source/generated-form binding must identify product grouping, field/index meanings, checked packing and decoding, and state reads, reconstruction, copies and resets. Returning an opaque whole product alone cannot establish these operations. G3's dimensions are planning allocations; this answer does not turn them into measured layout or acceptance limits. Inspecting and reconstructing state can use functional next-state values without choosing mutable source semantics.

**PROPOSED — return and continue control; NOT RUN.** With the same task, starting state and selected deterministic transition meanings, compare one invocation allowing `n` steps against `m` steps, return of that state, and a subsequent invocation allowing `n−m` more, for `0 ≤ m ≤ n`. Compare the complete computational state and terminal outcome. Include **two steps, return state, then three more versus five steps in one invocation**, with asymmetric updates and branch/helper changes. Bind terminal-state behavior in the selected subject so continuation preserves an already terminal result. Per-invocation reports and physical costs may differ; they are not the equality claimed here. Bound the work inside each transition as well as the number of transitions.

This selects an execution capability. A finished LoomLab research loop is not a Foundation prerequisite established by this choice. The checked connection that brings task input into Loom and returns its bounded result is still unbuilt. G3's earlier “owner subset pending” placeholder can now be filled with these choices; its exact controller binding and operational readiness remain open.

## 2. 2A: transfer, then authorized disposal

**SOURCE — selected intent.** Keep the factory example focused on acquisition, transfer and disposal. It constructs a function remembering one number and performs the selected checked addition. On success, transfer the function to its Loom caller, dispose of it there under **explicit permission or a selected elimination rule**, and return zero. On the selected recoverable failure, end the obligations already acquired and publish no factory function.

**PROPOSED — ownership controls; NOT RUN.** Establish actual acquisition before the failing addition, the success transfer, the caller's disposal authority, and complete normal/failure treatment. A zero result alone establishes neither transfer nor disposal. The selected realization supplies the resource and allocation evidence; source syntax alone does not prove acquisition. Disposal and consuming invocation are different ways of ending responsibility. Calling the factory result is not substituted for the selected disposal.

## 3. 3B: call both authorized copies

**SOURCE — selected intent.** The positive copying example duplicates one integer-capturing callable under the applicable duplication rule. With capture **5**, invoke the first resulting callable at **3** and the second at **10**, returning the ordered product **(8, 15)**. Each invocation follows 5A below. The two resulting callable values carry **two accountable obligations**, which need not mean two allocations. Ending one obligation must preserve the other's valid remaining use; shared backing cannot erase either obligation.

**INFERENCE — arithmetic expectations.** `5+3=8` and `5+10=15`. These equalities supply expected scalar results, not proof of authorized duplication, capture association, invocation or cleanup.

**PROPOSED — failure-position controls; NOT RUN.** Bind explicitly staged invocations and reach each intended failure:

- **First call overflows:** argument computation succeeds, then the selected addition inside the first committed invocation overflows. Its transferred obligation follows the invocation contract; the second copy remains subject to its current caller's failure-path ending duty. Publish no successful pair.
- **Second call overflows:** the first invocation has completed and its scalar result exists; the second committed invocation's selected addition overflows. Account for both completed and remaining duties and publish no successful pair.
- **Argument computation fails before the first invocation commits:** cleanup follows the current owners. Do not attribute either callable's obligation to an invocation that has not committed.

**SOURCE — selected different-capture neighbour.** A separate calculator-family subject constructs captures **5** and **11**, keeps both live until their selected uses, and invokes each at **3**, giving **(8, 14)**. **INFERENCE:** `5+3=8`, `11+3=14`. This discriminates environment association between distinct captures; it does not replace the copying example.

**PROPOSED — copying permission negative; NOT RUN.** The paired negative must refuse on the **copying permission alone**. Both ways of supplying the callable, and all unrelated context/operation permissions, must otherwise be valid and matched. An earlier source or admission refusal leaves this control not reached. Try the originally selected pair first and report a concrete obstacle before any agreed fallback is used. Two successful calls alone cannot establish duplication authority.

## 4. 4A: two parameters, two explicit arguments

**SOURCE — selected intent.** Use two declared parameters and two explicit arguments, with each argument supplying its corresponding parameter, for the four tail-loop repairs. A single product argument does not spread across two parameters. Selecting parameter correspondence introduces no new language-wide evaluation-order rule; the applicable order and recoverable-failure rules still govern. The staged copying controls above likewise do not choose a general argument-order rule.

**PROPOSED — state and stack controls; NOT RUN.** Check exact application grouping and transfer of old state into the next iteration. Include the asymmetric transition **(a, b) → (b, a+b)**. **INFERENCE:** starting at `(2, 5)` gives `(5, 7)`; `(5, 10)` exposes an incorrect overwrite. This checks simultaneous functional next-state construction without selecting mutable source semantics.

Establish bounded stack/resource behavior separately from the tail-recursive source form. A two-argument loop may carry a step allowance and a finite product of working values; supported access and reconstruction of that product are still required by choice 1. The old one-pair/two-parameter mismatch is not itself a repaired loop.

## 5. 5A now; narrow 5B is the first later extension

**SOURCE — selected intent.** For these Foundation calculator and copying examples, pass each selected callable into one ownership-taking invocation. Calculator inputs use separate functions; each authorized copy in 3B has its own such invocation. Responsibility transfers at the **selected invocation-commit point**. Before that point, recoverable failure follows the current owner's duties. After it, the invocation's checked normal and recoverable-failure contract governs the transferred obligation. A later failure does not undo an earlier committed stage. The caller ends only obligations it still holds; it does not destroy an already consumed callable a second time.

This is the lifecycle chosen for these examples, not a universal one-shot rule for Loom functions, repeated direct calls, recursion or future callable modes. Neither an integer capture nor an ownership label establishes consuming-call permission. The exact selected commit point must be associated with the actual source and generated application stages.

**SOURCE / PROPOSED — later extension priority.** Narrow borrowed calculator reuse, **5B**, is the first later extension. Select its concrete realization and extension scope after an implementation-cost comparison of the actual consuming and borrowed routes; neither route is assumed cheaper. The narrow scenario retains one integer-capturing owner in one Loom scope, makes two sequential scalar calls, returns scalar results, ends each borrow and disposes of the owner lawfully. Borrowed results, escaping borrows, concurrent use, capture storage and open-interface callbacks are outside that scenario. This priority does not change 5A's current example behavior or authorize immediate implementation.

## Permissions and remaining binding

**SOURCE — selected permission separation.** Duplication, disposal and invocation are separately justified operations. Selecting an example requests only the permissions and checks needed by that example; it does not grant those permissions to all callables or infer them from physical representation. Repeated duplication cannot stand in for borrowed reuse when duplication permission is absent.

**Scope statement.** These answers fix the intended program behavior. Exact source, admission, ownership and execution evidence will be bound later. Report a specific missing rule, unsupported combination or materially larger dependency rather than silently changing the selected program or moving it to another execution route. Existing capture-size, fresh-run, repeat and disclosure directions remain selected; **numerical acceptance limits are still unchosen**. This record grants no implementation, build, cutover, phase, acceptance or publication advancement. All controls proposed here are **NOT RUN**; independent review precedes repository use.
