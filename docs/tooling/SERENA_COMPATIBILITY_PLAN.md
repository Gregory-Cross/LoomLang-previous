# Serena compatibility and pilot status

Status: `BLOCKED_OPTIONAL_PREREQUISITE`; local LOOM-CODEX-TOOLS-1 delivery is not
blocked.

Observed native Windows host:

- Codex CLI: `0.153.0`; `codex mcp` supports list/get/add/remove/login/logout.
- Existing MCP registrations: `cua_repl` and `node_repl`; no Serena entry.
- Python: `3.12.10`.
- `serena`, `uv`, and `uvx`: not installed or discoverable.
- `rust-analyzer.exe` resolves only to the rustup shim; neither installed GNU nor
  MSVC component supplies the binary.
- No project `.codex/config.toml` or `.serena/project.yml` existed at entry.

No setup, download, global configuration, project trust, hook, PATH, Cargo, or
toolchain change was performed. The semantic-navigation pilot therefore could
not start, and its actual tool discovery, project binding, sentinel-path check,
native-versus-Serena benchmark, output limits, and desktop invocation remain
unverified.

## Pinned installation proposal (not executed)

Subject to separate approval, use the official `serena-agent 1.7.0` Python wheel
whose PyPI SHA-256 is:

```text
6dbf1459670d96fb0595f84932adef34260a6fe14ba5135b901fdb3c8c76e891
```

Install it into an isolated, explicitly named tool environment after separately
installing and pinning `uv`; do not use `latest`, global pip, or `serena setup
codex`. Verify the downloaded artifact hash before installation. Rollback is
removal of that isolated environment and any separately reviewed project-local
configuration.

Only after inspecting the installed `serena --help`, configuration schema, and
tool catalog should a project-bound stdio command be proposed. It must use an
explicit `--project C:\Users\gregg\Loom-release-repair` and `--context=codex`,
disable memory creation and editing/rename/delete/shell tools, and expose only the
bounded navigation/diagnostic tools from the implementation brief. The active
project and a sentinel file must be verified before trusting results.

Before every pilot activation, capture the local toolkit's complete repository
identity and independently ask Serena for the active project root plus a sentinel
path unique to `Loom-release-repair`. The resolved worktree, Git directory/common
directory, index path, ref state, HEAD, and object format must agree with the
requested local worktree. A response from another Loom checkout is
`WRONG_WORKTREE` and must not be used as semantic-navigation evidence.

References checked: official OpenAI Codex MCP/configuration/skills documentation,
official Serena client documentation, Serena GitHub releases, and the verified
PyPI `serena-agent` distribution record. Configuration examples are intentionally
not activated until the exact installed Serena schema is known.
