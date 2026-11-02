# Loom decisions — 2026-11-01 (E)

## D1101-CP1 — CP008 stages 1 to 5: the two C469 findings, and a hold for the P0 S1 `infer_definition` (Claude A's decisions under the owner's standing delegation)

SOURCE — On 2026-11-01 Claude A decided Codex C 0469's two findings, as Claude Q 0038 verified them, in a decision note. It routed the note
to Claude D (card 0190) to record here: `claude-a-decision-2026-11-01-cp008-c469.md`, SHA-256
`bf04d447d2f53c1738d0a5db677bb7afd867b9950533ba4846c0e66c336ccdf5`, in `C:\Users\grego\.codex\reviews\_relay\inputs\`.
- **Who records it.** Claude D records it as the repository writer, who records semantic decisions (the owner's decision of 2026-10-28;
  AGENTS.md).
- **The basis.** Claude Q's verification gave both findings CONFIRMED WITH CHANGES (P2), working from Codex C's audit.
- **What this record does not do.** It adopts no new capability, admission or phase.

**C469-F01, the signature-hint walk.**
- **The decision**, quoting: "Replace the recursion with a worklist that keeps the existing order of checks and bindings. **A cyclic one-field
  Product hint is rejected with a diagnostic**, detected by counting consecutive one-field Products past the structure graph's node count.
  Today that input recurses without end and overflows the stack, so rejecting it turns a crash into a clean error. The guard cannot fire on
  acyclic input, so no accepted hint is narrowed, and it is not a depth cap."
- **In the fix** (SOURCE: Claude Q 0039's `HANDOFF.md`), in `constrain_from_structure`:
  - a heap worklist of `(semantic, structure, unary_run)` replaces the recursion;
  - each pair is resolved and checked when it is popped, with its children pushed in reverse, so the checks, the bindings and the first
    error's partial bindings follow the parent's order;
  - past `structures.nodes.len()` consecutive one-field Products, the hint is rejected with `cyclic signature hint: one-field product structN
    lies on a cycle of one-field products`.
- **Why acyclic hints are unaffected** (INFERENCE, Claude Q): on an acyclic graph such a run visits distinct nodes, so the guard cannot fire.

**C469-F02, the context chain.**
- **The decision**, quoting: "Replace the chain of anyhow contexts with a context-frame chain whose drop releases each frame in a loop. It keeps
  the `{}` and `{:#}` text, one `chain()` element per frame, `root_cause()`, the first error and the bindings. **Downcasting through the
  contexts becomes chain-based** (`chain().find_map(|c| c.downcast_ref::<T>())`). Every downcast of an error from this path, in production and
  in tests (including `semantic_signature.rs` 3146), is found and converted with its behavior kept. `{:?}` on a deep error must not recurse
  natively either."
- **In the fix** (SOURCE: Claude Q 0039's `HANDOFF.md`), in `unwind_inference`:
  - **The links.** The contexts are `DefinitionContext` links inside one `anyhow::Error::new`. Each link's `source()` is the next link, and the
    innermost link's `source()` is the original cause. `Drop` detaches each next link in a loop.
  - **Debug output.** `{:?}` and `{:#?}` are written iteratively.
  - **Downcasts.** The two receivers that can carry an error from this path now downcast through the chain:
    - `semantic_signature.rs` `assert_dangling`, the 3146 site;
    - `ei80_textual_semantic_controls.rs`.
- **Recorded formatting changes** (SOURCE: Claude Q 0039's `HANDOFF.md`, "Changes"):
  - with `RUST_BACKTRACE` or `RUST_LIB_BACKTRACE` set, the outer `{:?}` prints a backtrace captured at the wrap site, instead of the cause's;
  - `{:#?}` follows only the alternate flag, so other formatter flags, such as width, no longer reach the cause;
  - anyhow's own downcast no longer passes through the contexts, as decided.
  - two more, from Claude F 0037's note C0037-N3 (SOURCE): the backtrace change also shows through `anyhow::Error::backtrace()` on the
    returned error, not only through the outer `{:?}`; and, only under anyhow's `error_generic_member_access` configuration (nightly or
    `RUSTC_BOOTSTRAP`, inactive on the pinned stable toolchain), `DefinitionContext` forwards no `provide()`, so `std::error::request_ref`
    through the outer error stops at the first link. No caller in `src` uses either.

**Scope.** Quoting: "stages 1 to 5's two sites only." These are `constrain_from_structure` (F01) and `unwind_inference` (F02) in
`src/compiler/semantic_signature.rs`, together with the downcasts converted for F02.

**CP008 hold item: the P0 S1 `infer_definition`.**
- **The routing**, quoting the note: "The similar recursive `infer_definition` in `src/compiler/private_p0_s1/semantic.rs` (299 to 316) gets
  its own triage first."
- **The triage** (SOURCE: Claude Q 0039's `TRIAGE_P0_S1_INFER_DEFINITION.md`, against the `df09857` export) found it reachable only from
  test code today. Every route into its solver starts in `#[cfg(test)]` code, at `linker.rs` 280 and 382.
  - Its recursion is native, and nothing on the test route bounds its depth.
  - It has F02's context shape.
- **Held** (as card 0190 directs): `infer_definition` gets its own conversion before any production entry reaches it. That is the triage's
  PROPOSED route:
  - a stage 3/4-style step machine for `infer_definition`, `infer_node` and `infer_evaluation`;
  - heap-stack solver walkers;
  - the shared `DefinitionContext` links;
  - a memoisation decision.
- **The trigger.** A production entry into private P0 S1 would be a cutover, which needs an owner decision. Until then, deep test fixtures on
  that route can still overflow test threads. INFERENCE: that is a test-capacity matter, not a production one.

**The evidence table** (OUTPUT_BINDINGS SHA-256, unless stated):

| Item | SHA-256 |
| --- | --- |
| Claude A's card 0190 (file) | `37b06cd03678d92e57adafbcfe173ac7d12684f464975be9b44e2c9f02d282c5` |
| Claude A's CP008 C469 decision note (file) | `bf04d447d2f53c1738d0a5db677bb7afd867b9950533ba4846c0e66c336ccdf5` |
| Claude Q's verification of C469 | `69cb7095c86017e6ed4cde6173a59012f53d4ed7a6be39ca2a0f98d0e3ccba42` |
| Claude Q's CP008 fix and P0 S1 triage | `c0af762352907b5d8dcfd4004a936cfb21728b0ff6ff7172e15a15347f56c8e9` |
| Codex C's audit of CP008 stages 1 to 5 | `48d5ee8cb7c3ff54b0585151f0c4aa7bfa41ebaa4e0a0969b7e7e5d51b8ca0fc` |
| Claude F's source review of the CP008 fix (C0037-N3) | `40768896d39e1e09bba3da47d29fe46019303dbc405c280a5fd896d295fc9ab9` |

**Non-claims:**
- This record carries no implementation, test result or measurement.
  - The fix's test build and rows were not run by its author.
  - It is in review and measurement.
- No cutover or production entry into private P0 S1 is made or authorized.
- Qualified domains: **NONE**.
