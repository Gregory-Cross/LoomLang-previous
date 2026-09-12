---
name: rust-dependency-source
description: Resolve the exact locked local Rust dependency and bounded API source without network access or silent version substitution.
---

# Exact dependency source

Run `python tools/codex/loom_dev.py --repo <root> dependency <crate>` with exact
`--version`, `--source`, feature, target, file, and symbol qualifiers when needed.
The tool starts from locked offline Cargo metadata. Multiple candidates remain
ambiguous. A cold cache remains `SOURCE_UNAVAILABLE_OFFLINE`; do not update the
lockfile, download a latest crate, or invent macro/cfg-expanded APIs.
