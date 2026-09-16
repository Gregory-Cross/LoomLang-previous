---
name: loom-review-package
description: Build or independently check a complete immutable Loom review package, including documentation, additions, deletions, and full patch round trips.
---

# Loom review packages

Default Loom review delivery location:
`C:\Users\gregg\.codex\reviews\Loom\<date-and-review-id>\`.
Keep final archives, checksums, verification receipts and received reviewer notes
together there; keep build caches and scratch work separate. When an outer ZIP
already includes its supplements, deliver that outer ZIP alone unless separate
files are requested. Preserve previously linked/pinned artifacts; verify hashes
when copying them to this location. This convention does not expand permissions;
if the destination is unavailable, use an allowed external location and report it.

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
