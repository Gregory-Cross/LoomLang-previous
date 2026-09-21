# Subject-isolated Cargo builds

EI22 exposed mutant-executable reuse; EI37 exposed the same problem with a
sparse-publication scratch experiment. **Every different executable source
subject uses a distinct build-output directory**, including main verification,
scratch copies, counterfactuals and mutants. Use the existing
`tools/codex/mutation_build.py` boundary, not only when a task is called mutation.
Historical scripts and invalid/corrected executions remain unchanged evidence.

The generalized `run_source_build` verifies a supplied file/hash inventory
before launch and again afterward. Its target marker binds normalized source
cwd, inventory digest, explicit toolchain/configuration, build argv and a digest
of the actual launch environment (excluding output routing). Different claims,
corrupt markers and populated unbound caches reject **before launch**. Do not
delete a marker or relabel an old cache to adopt it. Choose a fresh target. Exact
matching subjects can reuse their own cache; different source copies are also
separated even when their currently inventoried bytes agree.

This prevents accidental cache reuse, not malicious tampering or incomplete
input inventories. Include the complete executable input closure, locked
dependencies/build scripts/configuration and relevant generated inputs. Record
compiler/toolchain identity explicitly in `configuration`. A caller-supplied
inventory cannot prove its own completeness, and raw Cargo calls bypass the
helper. Target isolation is not a source-to-binary correctness proof.

Target directories must be explicit and fully absolute. The legacy two-role
selector requires disjoint directories in both directions; the generalized
launcher rejects a nested claimed target and source/target overlap. A parent
of a populated claimed target also fails the unbound-cache check. The helper
resolves existing aliases, copies the environment, and forces the selected directory through
`CARGO_TARGET_DIR` and `--target-dir`. Caller target/config overrides and the
`--` separator are rejected. Execution is direct; shell/executable overrides
are rejected. Python 3.12's Windows drive-relative `\\folder` is explicitly
rejected even though `os.path.isabs` accepts it.

## Integration at the existing Run boundary

Import the module through the selected repository's `tools/codex` path.
Use the following for build steps inside the existing output-file context:

```python
from mutation_build import source_target_dir, run_source_build

binding = dict(cwd=cwd, source_files=source_sha256_by_relative_path,
               configuration=recorded_toolchain_and_build_configuration,
               base_env={**env, **(extra or {})})
target = source_target_dir(str(external_target_root), argv, **binding)
p = run_source_build(target, argv, **binding, stdout=f, stderr=e)
executed_argv = p.args             # includes the forced --target-dir
```

All executable source variants use this boundary. The old two-role
`run_cargo_build` selector remains available, but now requires the same
`source_files` and `configuration` arguments and checks the selected target's
binding. A role label alone is no longer enough to launch.
Choose fresh, dedicated directories when transitioning from historical caches.
Formatting and execution of already selected test binaries remain their own
steps; do not append Cargo build options to them.

Keep the existing before/after source checks and record `executed_argv`,
cwd, exit status, output hashes, source inventory, toolchain/configuration
identity, the selected target directory, built executable hash and exact test
selection/results. Source/output correspondence still needs that evidence;
directory isolation alone does not establish it. Nonzero results are returned
unchanged, and the caller retains its existing expected-exit checks.
Require a fresh compiler artifact for the initial build of a new subject and
preserve matching debug symbols when using caller traces. A population check
such as EI37's 79 objects/23 results is an additional discriminator, never a
replacement for source/build/executable/invocation binding. No global dependency
clean or unrelated Rust matrix is needed to test this orchestration rule.

## Historical EI23 verification scope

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

## EI38 generalization verification

The expanded suite executes 28 tests under normal Python, `-O` and `-OO`:
27 pass and the same filesystem-symlink privilege check skips in each mode.
It covers exact-subject reuse, changed source/configuration/environment/cwd,
populated unbound caches, corrupted markers, source/target overlap, nested
claims, conflicting manifest selection, and changed inputs during execution.
Configuration is copied by value into the claim, including nested fields.
Tests check that rejected launches never reach the runner and retain existing
artifacts. Mock-runner controls establish the guard's decisions, not Cargo's
source-to-binary correctness; separate source/build/executable receipts remain
required. No unrelated full Rust suite was rerun to validate the helper.
