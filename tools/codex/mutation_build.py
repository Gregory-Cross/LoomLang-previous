"""Isolated Cargo target-directory helper for EI23 mutation builds.

Historical EI22 Run used one inherited CARGO_TARGET_DIR for both ordinary
and mutant sources, so Cargo reused a mutant executable in a later positive
matrix. This helper keeps two explicit absolute target directories, selects
one by role, and forces it through an explicit --target-dir argument.

Intended use is Cargo BUILD steps only (for example cargo test --no-run).
It is not a general runner framework and not a receipt schema.
"""
from __future__ import annotations

import os
from pathlib import Path
import subprocess

POSITIVE = "positive"
MUTANT = "mutant"
ROLES = (POSITIVE, MUTANT)
TARGET_ENV_VAR = "CARGO_TARGET_DIR"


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
    **run_kwargs
):
    """Run one Cargo BUILD step with the role target forced and isolated."""
    if "env" in run_kwargs:
        raise IsolatedBuildError("pass base_env, not env")
    if run_kwargs.get("shell", False) or "executable" in run_kwargs:
        raise IsolatedBuildError("builds require direct execution of cargo_argv")
    if run_kwargs.get("check", False):
        raise IsolatedBuildError("wrapper never uses check=True")
    run_kwargs.setdefault("check", False)
    argv = build_argv(role, positive_target_dir, mutant_target_dir, cargo_argv)
    env = build_environment(role, positive_target_dir, mutant_target_dir, base_env)
    call = runner if runner is not None else subprocess.run
    return call(argv, cwd=cwd, env=env, **run_kwargs)
