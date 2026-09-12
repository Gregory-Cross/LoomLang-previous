---
name: loom-adversarial-review
description: Review Loom source with exact path, caller, canonical-buffer provenance, precharge, and closure-ledger discipline; self-review is not approval.
---

# Loom adversarial review

Start with `python tools/codex/loom_dev.py --repo <root> inspection inventory
--scope <path>` to create a source-bound inventory, then resolve each lexical
candidate through bounded source reads. Keep B/D same-named helpers distinct by
full path. Record operand/owned buffers, observed caller, local and caller
precharge, source-read versus retained-write versus fresh-write provenance,
Ordering, explicit equality, frozen clause, minimal repair, receipt, and decision
provenance. An unresolved type/caller remains `SOURCE_EVIDENCE_REQUIRED`.

A bulk precharge can be valid; matching counters from one event stream is not a
coverage proof. Pre-effect tests must identify the targeted operation and prove
the preceding work was reached. This skill does not create independent approval.
