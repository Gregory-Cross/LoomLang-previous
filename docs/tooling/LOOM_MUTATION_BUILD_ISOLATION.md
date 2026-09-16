# Isolated positive and mutant Cargo builds

EI22 exposed reuse of a mutant test executable by a later positive build.
Use `tools/codex/mutation_build.py` for the build steps of the next mutation
runner. Historical EI22 scripts, failed attempts and corrected matrix remain
evidence of their original executions; this helper does not rewrite them.

Both target directories must be explicit, fully absolute and disjoint. The
helper resolves existing aliases, rejects equality and nesting in either
direction, copies the environment, and forces the selected directory through
`CARGO_TARGET_DIR` and `--target-dir`. Caller target/config overrides and the
`--` separator are rejected. Execution is direct; shell/executable overrides
are rejected. Python 3.12's Windows drive-relative `\\folder` is explicitly
rejected even though `os.path.isabs` accepts it.

## Integration at the existing Run boundary

Import the module through the selected repository's `tools/codex` path.
In the successor to EI22's `Run.run`, use the following for Cargo build steps
inside the existing output-file context:

```python
from mutation_build import run_cargo_build

p = run_cargo_build(
    cargo_role,                   # explicitly "positive" or "mutant"
    str(positive_target),         # selected disjoint absolute directories
    str(mutant_target),
    argv, cwd=cwd,
    base_env={**env, **(extra or {})},
    stdout=f, stderr=e,
)
executed_argv = p.args             # includes the forced --target-dir
```

Both ordinary and mutant build calls must use this boundary. Choose fresh,
dedicated directories when transitioning from historical shared caches.
Formatting and execution of already selected test binaries remain their own
steps; do not append Cargo build options to them.

Keep the existing before/after source checks and record `executed_argv`,
cwd, exit status, output hashes, source inventory, toolchain/configuration
identity, the selected target directory, built executable hash and exact test
selection/results. Source/output correspondence still needs that evidence;
directory isolation alone does not establish it. Nonzero results are returned
unchanged, and the caller retains its existing expected-exit checks.

## Verification scope

The Muse trial supplied the initial helper and tests. Primary review found and
fixed its rooted-but-drive-relative Windows path acceptance, added a regression,
and restricted direct process execution. The original delivery is preserved
outside the repository and assessed separately.

Final tooling check: 18 tests per normal, `-O` and `-OO` execution, with 17
passes and one explicit symlink-privilege skip in each. Six independently
written boundary checks passed. No Cargo, Rust matrix or compiler mutation
was executed. Actual filesystem symlink behavior remains unexecuted on this
Windows sandbox; the implementation uses the standard realpath resolution.

This prepares the execution boundary for the next mutation task. It does not
close the private census/reservation work or supply the separate EA owner act.
