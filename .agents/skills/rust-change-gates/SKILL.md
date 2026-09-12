---
name: rust-change-gates
description: Plan or execute Loom's edit, review, or read-only freeze-check verification profile with source-bound receipts and explicit omissions.
---

# Rust change gates

Use the shared toolkit:

```text
python tools/codex/loom_dev.py --repo <root> verify plan --lane <lane> --profile <edit|review|freeze-check>
python tools/codex/loom_dev.py --repo <root> verify run --lane <lane> --profile <profile> --artifact-dir <external-new-directory>
```

For `freeze-check`, also supply `--review-decision`, `--review-package`, the
reviewer-anchored `--expected-base`, and every `--expected-task-path` used by the
approved package. The decision must bind the package digest and review-subject
identity; the clean HEAD must reproduce that subject exactly.

Never downgrade a mandatory review gate. Required test enumeration selecting zero
or missing tests fails. Preserve logs and report failures, warnings, ignored and
filtered tests, stale inputs, and every omitted gate. Freeze-check is read-only
and cannot commit, tag, publish, or create approval.
