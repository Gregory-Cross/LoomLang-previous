"""Subject-bound Cargo builds, including main, mutant and scratch sources.

Historical EI22 Run used one inherited CARGO_TARGET_DIR for both ordinary
and mutant sources, so Cargo reused a mutant executable in a later positive
matrix. EI37 exposed the same failure with a scratch experiment. Every launcher
now binds its selected output directory to an exact supplied source subject,
configuration and environment before forcing the target through Cargo.

Intended use is Cargo BUILD steps only (for example cargo test --no-run).
It is not a general runner framework and not a receipt schema.
"""
from __future__ import annotations

import os
import hashlib
import json
from pathlib import Path
import subprocess

POSITIVE = "positive"
MUTANT = "mutant"
ROLES = (POSITIVE, MUTANT)
TARGET_ENV_VAR = "CARGO_TARGET_DIR"
SUBJECT_MARKER = ".loom-build-subject.json"


class IsolatedBuildError(ValueError):
    """Raised when a role, target directory, or cargo argument is unsafe."""


def _canonical(path_str):
    """Normalize for comparison; resolve existing symlink aliases."""
    real = os.path.realpath(path_str)
    if os.name == "nt":
        real = os.path.normcase(real)
    return real


def _within(child, parent):
    """Return True when canonical child equals parent or sits under it."""
    if child == parent:
        return True
    sep = os.sep
    prefix = parent.rstrip(sep) + sep
    return child.startswith(prefix)


def validate_target_dirs(role, positive_target_dir, mutant_target_dir):
    """Validate role and both dirs; return the selected target directory."""
    if role not in ROLES:
        raise IsolatedBuildError(
            "unknown role %r (expected 'positive' or 'mutant')" % (role,)
        )
    for label, value in (
        ("positive_target_dir", positive_target_dir),
        ("mutant_target_dir", mutant_target_dir),
    ):
        if not isinstance(value, str) or value.strip() == "":
            raise IsolatedBuildError(label + " must be a non-empty string")
        # Python 3.12's ntpath.isabs accepts '\\rooted' despite its cwd-dependent
        # drive. Cargo may run with a different cwd, so require a complete anchor.
        if not Path(value).is_absolute():
            raise IsolatedBuildError(label + " must be absolute: %r" % (value,))
    pos_c = _canonical(positive_target_dir)
    mut_c = _canonical(mutant_target_dir)
    if pos_c == mut_c:
        raise IsolatedBuildError("positive and mutant target dirs alias")
    if _within(pos_c, mut_c) or _within(mut_c, pos_c):
        raise IsolatedBuildError("target dirs must not nest or overlap")
    if role == POSITIVE:
        return positive_target_dir
    return mutant_target_dir


def build_environment(role, positive_target_dir, mutant_target_dir, base_env=None):
    """Return a copy of base_env with CARGO_TARGET_DIR set to the role target."""
    selected = validate_target_dirs(role, positive_target_dir, mutant_target_dir)
    if base_env is None:
        env = dict(os.environ)
    else:
        env = dict(base_env)
    env[TARGET_ENV_VAR] = selected
    return env


def _reject_conflicting_args(argv):
    """Reject caller args that could defeat the selected build target."""
    for arg in argv[1:]:
        if not isinstance(arg, str):
            continue
        if arg == "--":
            raise IsolatedBuildError("refusing '--' separator in build wrapper")
        if arg == "--target-dir" or arg.startswith("--target-dir="):
            raise IsolatedBuildError("refusing caller --target-dir")
        if arg == "--manifest-path" or arg.startswith("--manifest-path="):
            raise IsolatedBuildError("build the manifest in the bound cwd")
        if arg == "--config" or arg.startswith("--config="):
            raise IsolatedBuildError("refusing caller --config override")
        if arg == "-c" or (arg.startswith("-c") and not arg.startswith("--")):
            raise IsolatedBuildError("refusing caller -c override")


def build_argv(role, positive_target_dir, mutant_target_dir, cargo_argv):
    """Validate, then append an explicit --target-dir for the role target."""
    selected = validate_target_dirs(role, positive_target_dir, mutant_target_dir)
    if not isinstance(cargo_argv, (list, tuple)) or len(cargo_argv) == 0:
        raise IsolatedBuildError("cargo_argv must be a non-empty list")
    argv = [str(a) for a in cargo_argv]
    _reject_conflicting_args(argv)
    return argv + ["--target-dir", selected]


def run_cargo_build(
    role,
    positive_target_dir,
    mutant_target_dir,
    cargo_argv,
    cwd=None,
    base_env=None,
    runner=None,
    source_files=None,
    configuration=None,
    **run_kwargs
):
    """Legacy role selector; launching now also requires a bound source subject."""
    selected = validate_target_dirs(role, positive_target_dir, mutant_target_dir)
    return run_source_build(selected, cargo_argv, cwd=cwd, source_files=source_files,
                            configuration=configuration, base_env=base_env,
                            runner=runner, **run_kwargs)


def _json_bytes(value):
    try:
        return json.dumps(value, sort_keys=True, separators=(",", ":"),
                          ensure_ascii=True, allow_nan=False).encode("utf-8")
    except (TypeError, ValueError) as exc:
        raise IsolatedBuildError("build configuration is not canonical JSON") from exc


def _absolute(value, label):
    if not isinstance(value, str) or not Path(value).is_absolute():
        raise IsolatedBuildError(label + " must be fully absolute")
    return _canonical(value)


def _file_hash(path):
    # Long Windows compiler paths must not silently disappear from the subject.
    if os.name == "nt" and not path.startswith("\\\\?\\"):
        path = "\\\\?\\UNC\\" + path[2:] if path.startswith("\\\\") else "\\\\?\\" + path
    h = hashlib.sha256()
    with open(path, "rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def _subject(cwd, source_files, configuration, argv, env):
    root = _absolute(cwd, "source cwd")
    if not isinstance(source_files, dict) or not source_files:
        raise IsolatedBuildError("a nonempty source-file SHA-256 inventory is required")
    if not isinstance(configuration, dict) or not configuration:
        raise IsolatedBuildError("explicit toolchain/build configuration is required")
    seen = set()
    for name, expected in source_files.items():
        if (not isinstance(name, str) or not name or Path(name).is_absolute()
                or ".." in Path(name).parts or Path(name).drive):
            raise IsolatedBuildError("source members must be relative paths within cwd")
        path = _canonical(os.path.join(root, name))
        if not _within(path, root) or path in seen:
            raise IsolatedBuildError("source inventory escapes cwd or aliases another member")
        seen.add(path)
        if (not isinstance(expected, str) or len(expected) != 64
                or any(c not in "0123456789abcdef" for c in expected)):
            raise IsolatedBuildError("source hashes must be lowercase SHA-256")
        try:
            actual = _file_hash(path)
        except OSError as exc:
            raise IsolatedBuildError("source member is unavailable: " + name) from exc
        if actual != expected:
            raise IsolatedBuildError("source member hash mismatch: " + name)
    # Bind actual launch environment without retaining secrets as plaintext.
    # The selected output directory is routing, not another input subject.
    environment = {k: v for k, v in env.items() if k != TARGET_ENV_VAR}
    return dict(schema="loom.build-subject.v1", cwd=root,
                source_sha256=hashlib.sha256(_json_bytes(source_files)).hexdigest(),
                configuration=json.loads(_json_bytes(configuration)), argv=list(argv),
                environment_sha256=hashlib.sha256(_json_bytes(environment)).hexdigest())


def source_target_dir(target_root, cargo_argv, *, cwd, source_files,
                      configuration, base_env=None):
    """Choose a subject-specific child directory without creating or building it."""
    root = _absolute(target_root, "target root")
    argv = _validated_argv(cargo_argv)
    env = dict(os.environ if base_env is None else base_env)
    subject = _subject(cwd, source_files, configuration, argv, env)
    return os.path.join(root, hashlib.sha256(_json_bytes(subject)).hexdigest())


def _validated_argv(cargo_argv):
    if not isinstance(cargo_argv, (list, tuple)) or not cargo_argv:
        raise IsolatedBuildError("cargo_argv must be a non-empty list")
    if not all(isinstance(arg, str) and arg for arg in cargo_argv):
        raise IsolatedBuildError("cargo arguments must be nonempty strings")
    argv = list(cargo_argv)
    _reject_conflicting_args(argv)
    return argv


def _claim_target(selected, subject):
    target = Path(selected)
    if any((parent / SUBJECT_MARKER).exists() for parent in target.parents):
        raise IsolatedBuildError("target nests within another claimed build directory")
    marker = target / SUBJECT_MARKER
    encoded = _json_bytes(subject)
    target.mkdir(parents=True, exist_ok=True)
    if not marker.exists():
        # Never bless an inherited populated cache with unknown provenance.
        if any(target.iterdir()):
            raise IsolatedBuildError("nonempty target directory has no subject binding")
        try:
            with marker.open("xb") as stream:
                stream.write(encoded)
        except FileExistsError:
            pass  # A racing claim must match below; partial writes fail closed.
    try:
        if marker.read_bytes() != encoded:
            raise IsolatedBuildError("target directory is bound to an incompatible subject")
    except OSError as exc:
        raise IsolatedBuildError("target subject binding is unreadable") from exc


def run_source_build(target_dir, cargo_argv, *, cwd, source_files,
                     configuration, base_env=None, runner=None, **run_kwargs):
    """Guard any executable source subject, not just a named mutation role.

    This is an accidental-cache-contamination boundary, not source authentication.
    The caller must inventory the complete build input closure and retain build,
    executable and invocation receipts. Uninstrumented Cargo calls bypass it.
    """
    if "env" in run_kwargs:
        raise IsolatedBuildError("pass base_env, not env")
    if run_kwargs.get("shell", False) or "executable" in run_kwargs:
        raise IsolatedBuildError("builds require direct execution of cargo_argv")
    if run_kwargs.get("check", False):
        raise IsolatedBuildError("wrapper never uses check=True")
    run_kwargs.setdefault("check", False)
    argv = _validated_argv(cargo_argv)
    env = dict(os.environ if base_env is None else base_env)
    subject = _subject(cwd, source_files, configuration, argv, env)
    selected = _absolute(target_dir, "target directory")
    if _within(selected, subject['cwd']) or _within(subject['cwd'], selected):
        raise IsolatedBuildError("source and target directories must not overlap")
    _claim_target(selected, subject)
    env[TARGET_ENV_VAR] = selected
    call = runner if runner is not None else subprocess.run
    result = call(argv + ["--target-dir", selected], cwd=cwd, env=env, **run_kwargs)
    if _subject(cwd, source_files, configuration, argv, env) != subject:
        raise IsolatedBuildError("build subject changed during execution")
    return result
