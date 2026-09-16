# External Verus charge pilot

Completed within the owner-authorized experiment; no compiler integration or
new Foundation gate. The source subject is `i2p_private_candidate.rs` SHA256
`2161bb99324f8b80c6bb86d41058297153a2cb8f7c90932d02bf53f84e641f4e`.

## Verified claim and source correspondence

The external copy preserves exact executable statements for `resource_state`,
`set_resource` and `charge`, all fourteen resource variants and sixteen limit/
counter fields. It projects the two reachable error variants and excludes the
original cfg(test) terminal/Drop instrumentation. It adds specifications, not a
different executable algorithm or coherent-state precondition.

For every usize input state, the contract proves exact success iff category and
aggregate sums fit their limits; ordered category-overflow, category-limit,
aggregate-overflow, aggregate-limit errors and payloads; both successful updates;
unchanged counters on rejection; and all limits/unselected fields preserved.
It does not establish that the requested charge is sufficient for a caller's work.

Verus reports six functions verified, zero errors: the three target/helper
functions plus three derived Clone implementations. Four mutants respectively
always reject, omit a successful update, update before later rejection, or reverse
error precedence. Every mutant fails its postcondition decisively, with no parser
failure or timeout. Ordinary offline/locked Rust compilation of the same annotated
body passes eighteen tests: fourteen resources times thirteen explicit cases,
plus four tests of the exact copied `reconstruction_append` caller. Caller sequencing
is inspected/tested, not formally proved; allocation failure is outside the claim.

Root independently checked normalized executable-body/declaration/caller
correspondence, all six result receipts, final source pins, and unchanged mutant
specifications/helpers (ignoring a terminal blank line). A fresh root proof rerun
again verified six functions with zero errors. The initial syntax failure and its
preimage are retained; only post-state notation changed before the successful run.

## Tool and trust boundary

Isolated Verus 0.2026.09.06.8dea4a2, exact commit
`8dea4a2196ebf99449fe2f141a2fb30acae3f17c`, Rust 1.98.0 MSVC,
vstd 0.0.0-2026-09-06-0133 and Z3 4.16.0 were pinned. Loom's normal Rust version,
Cargo lockfile, default toolchain and production sources were not changed.
Proof commands used `--no-cheating`, one prover thread and rlimit10.

No pilot-defined assumptions, admitted lemmas, trusted target bodies or executable
configuration split were introduced. Imported vstd is nevertheless trusted:
checked-add, Option/Result and control-flow contracts, strings, datatypes, framing,
arithmetic and Clone foundations participate. In particular, unchanged `?` uses
the upstream `spec_from_blanket_identity` lemma, whose pinned implementation
contains `admit()`. This experiment does not prove that lemma or reverify bundled
vstd. Verus's encoding/erasure, solver and Rust/platform semantics remain trusted.

The positive root rerun took 2.312 seconds; initial ordinary dependency compilation
and tests took 94.984 seconds. These are named experimental command intervals,
not an end-to-end development speedup or long-term maintenance estimate.

## Retained evidence and next use

External evidence root:
`C:/Users/gregg/.codex/visualizations/2026/09/09/01a08789-1ad8-7a33-bd8d-b930ac441eb7/verus0912`.
`PROOF_REPORT.md` SHA256
`2c8228b6abf90dec85b3ec07ff09f5d43ede2fc341762a00f480890cba73a633`
lists all source/tool/dependency and run hashes. `parent-check.json` records root
correspondence/receipt checks; root rerun receipt
`runs/20260913T020949302827Z/receipt.json` SHA256
`af50d49f4c8a85800c6545637a0a9a43657837bd0465d54c6aa546d72cef2cf9`.
Proof kernel SHA256:
`d9caefe0bd557dc802578a275ecff037625191ddd22b30389622eb34973f7620`.

Do not treat an extracted-copy theorem as proof of the integrated compiler,
observer terminal behavior, caller coverage, retained representation sufficiency,
whole-program correctness or current capacity admission. A future shared private
kernel would eliminate duplication, but that interface change needs separate
review and normal compiler gates. Preserve terminal instrumentation and error
mapping; do not turn this pilot into a universal reservation framework.
