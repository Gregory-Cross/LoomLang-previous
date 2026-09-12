---
name: loom-review-package
description: Build or independently check a complete immutable Loom review package, including documentation, additions, deletions, and full patch round trips.
---

# Loom review packages

Invoke explicitly. Classify every dirty path with `--task-path` or `--exclude`, and
write the package outside the worktree:

```text
python tools/codex/loom_dev.py --repo <root> package build --base <commit> --output <new.zip> --task-path <glob> --exclude <glob> --evidence [ROLE=]<unchanged-repo-path>
python tools/codex/loom_dev.py --repo <root> package verify <zip> --expected-base <full-object-id> --expected-task-path <glob>
python tools/codex/loom_dev.py package verify <zip> --without-local-base --expected-base <full-object-id> --expected-task-path <glob>
```

The builder uses a temporary index and stable byte capture. The checker validates
safe paths, exact manifest coverage, pre/postimages, local base blobs when
available, role-tagged immutable evidence, and full forward/reverse patch
application. `package verified for
review` is not independent approval, freeze authority, or proof of remote state.
