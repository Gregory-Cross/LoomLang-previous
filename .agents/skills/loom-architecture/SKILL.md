---
name: loom-architecture
description: Route a bounded Loom compiler or semantic task to current authority and exact clauses without loading blanket historical architecture.
---

# Loom architecture routing

1. Discover the actual repository state.
2. Run `python tools/codex/loom_dev.py --repo <root> context --lane <lane> --topic <topic>`.
3. Treat `STALE` or `SOURCE_EVIDENCE_REQUIRED` as unresolved authority, not permission to guess.
4. Read only the returned clauses, active-lane brief, and exact source needed.
5. Preserve lane stop rules. Do not use this skill to approve a freeze or advance a phase.

Use this skill for semantic boundaries, proof-bearing tests, instrumentation, or
contract edits. Skip it for unrelated formatting or mechanical file operations.

## Scoped context (moved from AGENTS.md, 2026-11-09)

- With a valid scoped snapshot, use `loom_dev.py context delta`, then `context show` for exact ranges/hunks; external cache commands are in `docs/tooling/LOOM_CONTEXT_DELTA.md`.
- Prefer targeted reads over unnecessary broad snapshots.
- An unchanged hash proves byte equality, not a conclusion, dependency closure or approval. Inspection receipts record content prepared for display only.
- Reopen source for dependency, authority, missing-context or adversarial checks; qualify identically named helpers by exact path.
- Caches replace no verification, source review, independent approval or freeze gate.
