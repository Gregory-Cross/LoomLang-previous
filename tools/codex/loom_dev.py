#!/usr/bin/env python3
"""Deterministic repository-local developer tooling for Loom.

Evidence plumbing only: this program never stages the real index, executes
hooks, fetches, commits, tags, publishes, or changes compiler authority.
"""
from __future__ import annotations

import argparse
import importlib.util
from types import SimpleNamespace
import datetime as dt
import fnmatch
import hashlib
import json
import os
import platform
import re
import shlex
import shutil
import stat
import subprocess
import sys
import tempfile
import time
import uuid
import zipfile
from pathlib import Path, PurePosixPath
from typing import Any, Sequence

VERSION = "LOOM-CODEX-TOOLS-1"
SCHEMA_VERSION = 2
POLICY_PATH = Path(__file__).with_name("policy.json")
STATES = {"FAILED", "BLOCKED", "BUSY", "NOT_RUN", "STALE", "PASSED", "UNPARSED",
          "IN_PROGRESS", "ABORTED", "TIMEOUT", "STALE_APPROVAL"}
FINAL_STATES = STATES - {"IN_PROGRESS"}
COMPLETE_RECEIPT_STATES = {"PASSED", "FAILED", "BLOCKED"}
FIXED_ZIP_TIME = (1980, 1, 1, 0, 0, 0)
MAX_FILE = 128 * 1024 * 1024
MAX_TOTAL = 512 * 1024 * 1024
_TOOLCHAIN_CACHE: dict[tuple[str, ...], dict[str, Any]] = {}


class ToolError(RuntimeError):
    def __init__(self, state: str, message: str):
        if state not in STATES:
            raise ValueError(state)
        self.state = state
        super().__init__(message)


def now() -> str:
    return dt.datetime.now(dt.timezone.utc).isoformat().replace("+00:00", "Z")


def hash_bytes(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def hash_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    return digest.hexdigest()


def canonical_json(value: Any) -> bytes:
    return (json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":")) + "\n").encode()


def atomic_write(path: Path, data: bytes) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_name(f".{path.name}.{os.getpid()}.{uuid.uuid4().hex}.tmp")
    try:
        with temporary.open("xb") as handle:
            handle.write(data)
            handle.flush()
            os.fsync(handle.fileno())
        os.replace(temporary, path)
    finally:
        temporary.unlink(missing_ok=True)


def write_json(path: Path, value: Any) -> None:
    atomic_write(path, json.dumps(value, ensure_ascii=False, sort_keys=True, indent=2).encode() + b"\n")


def load_policy(path: Path = POLICY_PATH) -> dict[str, Any]:
    try:
        value = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise ToolError("BLOCKED", f"cannot load policy {path}: {exc}") from exc
    if value.get("schema_version") != SCHEMA_VERSION:
        raise ToolError("BLOCKED", "unsupported policy schema")
    if not isinstance(value.get("policy_version"), str):
        raise ToolError("BLOCKED", "policy_version is required")
    return value


def toolkit_source_identity() -> str:
    return hash_file(Path(__file__).resolve())


def host_runtime_identity() -> dict[str, str]:
    return {
        "host": platform.node(),
        "os": platform.platform(),
        "python": platform.python_version(),
        "python_implementation": platform.python_implementation(),
    }


def execution_runtime_identity(repo: Path, command: Sequence[str]) -> dict[str, Any]:
    argv = tuple(command)
    cache_key = (str(repo.resolve()), *argv)
    if cache_key in _TOOLCHAIN_CACHE:
        return _TOOLCHAIN_CACHE[cache_key]
    result: dict[str, Any] = {"python_executable": str(Path(sys.executable).resolve()),
                              "python_version": platform.python_version()}
    if argv and Path(argv[0]).name.casefold() in {"cargo", "cargo.exe"}:
        selector = argv[1] if len(argv) > 1 and argv[1].startswith("+") else None
        cargo_argv = [argv[0], *([selector] if selector else []), "-Vv"]
        rustc_argv = (["rustup", "run", selector[1:], "rustc", "-vV"] if selector
                      else ["rustc", "-vV"])
        for name, tool_argv in (("cargo", cargo_argv), ("rustc", rustc_argv)):
            observed = run(tool_argv, repo, check=False, timeout=15)
            result[name] = {"argv": tool_argv, "exit_code": observed.returncode,
                            "output": (observed.stdout + observed.stderr).decode("utf-8", "replace").strip()}
    _TOOLCHAIN_CACHE[cache_key] = result
    return result


def safe_env(extra: dict[str, str] | None = None) -> dict[str, str]:
    env = os.environ.copy()
    if extra:
        env.update(extra)
    # Retain command-scope configuration supplied by the host (including its
    # exact safe.directory entries). Never broaden trust or write Git config.
    raw_count = env.get("GIT_CONFIG_COUNT", "") or "0"
    if not re.fullmatch(r"[0-9]+", raw_count) or len(raw_count) > 10:
        raise ToolError("BLOCKED", "INVALID_GIT_ENVIRONMENT: invalid GIT_CONFIG_COUNT")
    count = int(raw_count)
    # Every declared pair needs two environment entries; bound validation by
    # the already-present environment rather than iterating an arbitrary count.
    if count > len(env) // 2:
        raise ToolError("BLOCKED", "INVALID_GIT_ENVIRONMENT: incomplete Git configuration pairs")
    for index in range(count):
        key = env.get(f"GIT_CONFIG_KEY_{index}")
        value = env.get(f"GIT_CONFIG_VALUE_{index}")
        if not key or value is None or "\x00" in key or "\x00" in value:
            raise ToolError("BLOCKED", f"INVALID_GIT_ENVIRONMENT: invalid Git configuration pair {index}")

    safeguards = (("core.hooksPath", os.devnull), ("diff.external", ""))
    # safe_env is also used on environments already prepared by this helper.
    # Keep that operation idempotent rather than appending on each nesting.
    has_suffix = count >= 2 and all(
        env[f"GIT_CONFIG_KEY_{count - 2 + index}"] == key
        and env[f"GIT_CONFIG_VALUE_{count - 2 + index}"] == value
        for index, (key, value) in enumerate(safeguards))
    if not has_suffix:
        for index, (key, value) in enumerate(safeguards, start=count):
            env[f"GIT_CONFIG_KEY_{index}"] = key
            env[f"GIT_CONFIG_VALUE_{index}"] = value
        count += len(safeguards)
    env["GIT_CONFIG_COUNT"] = str(count)
    env.pop("GIT_EXTERNAL_DIFF", None)
    env["GIT_TERMINAL_PROMPT"] = "0"
    env["GIT_OPTIONAL_LOCKS"] = "0"
    return env


def run(argv: Sequence[str], cwd: Path, *, check: bool = True,
        env: dict[str, str] | None = None, timeout: float | None = None,
        input_bytes: bytes | None = None) -> subprocess.CompletedProcess[bytes]:
    result = subprocess.run(list(argv), cwd=cwd, env=safe_env(env), input=input_bytes,
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                            timeout=timeout, shell=False)
    if check and result.returncode:
        raise ToolError("FAILED", f"command failed ({result.returncode}): {shlex.join(argv)}\n" +
                        result.stderr.decode("utf-8", "replace")[-4000:])
    return result


def _terminate_process_tree(process: subprocess.Popen[bytes]) -> None:
    if process.poll() is not None:
        return
    if os.name == "nt":
        subprocess.run(["taskkill", "/PID", str(process.pid), "/T", "/F"],
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, shell=False)
    else:
        process.terminate()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.kill()


def execute_captured(argv: Sequence[str], cwd: Path, env: dict[str, str],
                     timeout: float | None) -> dict[str, Any]:
    creationflags = subprocess.CREATE_NEW_PROCESS_GROUP if os.name == "nt" else 0
    process = subprocess.Popen(list(argv), cwd=cwd, env=safe_env(env), stdout=subprocess.PIPE,
                               stderr=subprocess.PIPE, shell=False, creationflags=creationflags)
    try:
        stdout, stderr = process.communicate(timeout=timeout)
        return {"state": "FINISHED", "exit_code": process.returncode, "stdout": stdout, "stderr": stderr}
    except subprocess.TimeoutExpired as exc:
        _terminate_process_tree(process)
        stdout, stderr = process.communicate()
        return {"state": "TIMEOUT", "exit_code": process.returncode,
                "stdout": stdout or (exc.stdout or b""), "stderr": stderr or (exc.stderr or b"")}
    except KeyboardInterrupt:
        _terminate_process_tree(process)
        stdout, stderr = process.communicate()
        return {"state": "ABORTED", "exit_code": process.returncode,
                "stdout": stdout, "stderr": stderr}


def git(repo: Path, args: Sequence[str], *, check: bool = True,
        env: dict[str, str] | None = None) -> bytes:
    return run(["git", "-c", "core.quotepath=false", "-c", f"core.hooksPath={os.devnull}", *args],
               repo, check=check, env=env).stdout


def _absolute_git_path(repo: Path, value: str) -> Path:
    candidate = Path(value)
    return candidate.resolve() if candidate.is_absolute() else (repo / candidate).resolve()


def repo_root(path: Path, *, enforce_invocation_worktree: bool = False) -> Path:
    requested = path.resolve()
    root = requested
    found = run(["git", "rev-parse", "--show-toplevel"], root, check=False)
    if found.returncode:
        detail = found.stderr.decode("utf-8", "replace").strip()[-2000:]
        raise ToolError("BLOCKED", f"GIT_REPOSITORY_DISCOVERY_FAILED: {root}; "
                        f"exit={found.returncode}; {detail or 'Git returned no diagnostic'}")
    actual = Path(found.stdout.decode().strip()).resolve()
    if actual != root:
        raise ToolError("BLOCKED", f"WRONG_WORKTREE: requested {requested}, resolved {actual}")
    if enforce_invocation_worktree:
        invocation = Path.cwd().resolve()
        invoked = run(["git", "rev-parse", "--show-toplevel"], invocation, check=False)
        if invoked.returncode == 0:
            invocation_root = Path(invoked.stdout.decode().strip()).resolve()
            if invocation_root != actual:
                raise ToolError("BLOCKED", f"WRONG_WORKTREE: launched from {invocation_root}, requested {actual}")
    return root


def repository_identity(repo: Path, requested: Path | None = None) -> dict[str, Any]:
    repo = repo_root(repo)
    git_dir = _absolute_git_path(repo, git(repo, ["rev-parse", "--git-dir"]).decode().strip())
    common_dir = _absolute_git_path(repo, git(repo, ["rev-parse", "--git-common-dir"]).decode().strip())
    current_index = index_path(repo).resolve()
    symbolic = git(repo, ["symbolic-ref", "--quiet", "HEAD"], check=False).decode().strip()
    branch_state = {"kind": "branch", "ref": symbolic} if symbolic else {"kind": "detached", "ref": None}
    result = {
        "requested_repository_path": str((requested or repo).resolve()),
        "resolved_toplevel": str(repo),
        "resolved_git_dir": str(git_dir),
        "resolved_git_common_dir": str(common_dir),
        "current_index_path": str(current_index),
        "current_index_sha256": hash_file(current_index),
        "current_index_content_sha256": hash_bytes(git(repo, ["ls-files", "-s", "-z"])),
        "branch_ref_state": branch_state,
        "head_object_id": git(repo, ["rev-parse", "HEAD"]).decode().strip(),
        "git_object_format": git(repo, ["rev-parse", "--show-object-format"]).decode().strip(),
        "worktree_root": str(repo),
    }
    identity = {key: result[key] for key in result
                if key not in {"requested_repository_path", "current_index_sha256"}}
    result["worktree_identity_sha256"] = hash_bytes(canonical_json(identity))
    return result


def evidence_envelope(repo: Path, policy: dict[str, Any], record_type: str,
                      *, created_utc: str | None = None) -> dict[str, Any]:
    return {
        "schema_version": SCHEMA_VERSION,
        "record_type": record_type,
        "toolkit_version": VERSION,
        "toolkit_source_identity": toolkit_source_identity(),
        "policy_version": policy["policy_version"],
        "policy_sha256": hash_bytes(canonical_json(policy)),
        "creation_timestamp": created_utc or now(),
        "host_runtime_identity": host_runtime_identity(),
        "repository_identity": repository_identity(repo),
        "evidence_content_hash_algorithm": "sha256",
    }


def require_schema(value: dict[str, Any], record_type: str,
                   supported_versions: set[int] | None = None) -> None:
    versions = supported_versions or {SCHEMA_VERSION}
    if value.get("schema_version") not in versions:
        raise ToolError("BLOCKED", f"UNSUPPORTED_SCHEMA_VERSION: {value.get('schema_version')!r}")
    if value.get("record_type") != record_type:
        raise ToolError("BLOCKED", f"unexpected record type: {value.get('record_type')!r}")


def split_z(data: bytes) -> list[str]:
    return [part.decode("utf-8", "surrogateescape") for part in data.split(b"\0") if part]


def relpath(path: str) -> str:
    if "\\" in path or "\0" in path or any(ord(character) < 32 for character in path):
        raise ToolError("FAILED", f"unsafe repository path: {path!r}")
    value = path
    pure = PurePosixPath(value)
    reserved = {"CON", "PRN", "AUX", "NUL", *(f"COM{i}" for i in range(1, 10)),
                *(f"LPT{i}" for i in range(1, 10))}
    if (pure.is_absolute() or ".." in pure.parts or not pure.parts or ":" in value or
            value.startswith("//") or any(not part or part.endswith((".", " ")) or
            part.split(".", 1)[0].upper() in reserved for part in pure.parts)):
        raise ToolError("FAILED", f"unsafe repository path: {path!r}")
    return pure.as_posix()


def index_path(repo: Path) -> Path:
    value = Path(git(repo, ["rev-parse", "--git-path", "index"]).decode().strip())
    return value if value.is_absolute() else repo / value


def status(repo: Path) -> list[str]:
    return git(repo, ["status", "--porcelain=v1", "--untracked-files=all"]).decode("utf-8", "replace").splitlines()


def tracked(repo: Path) -> list[dict[str, str]]:
    rows = []
    for token in split_z(git(repo, ["ls-files", "-s", "-z"])):
        meta, path = token.split("\t", 1)
        mode, oid, stage = meta.split()
        if stage != "0":
            raise ToolError("BLOCKED", f"unmerged index entry: {path}")
        if mode == "160000":
            raise ToolError("BLOCKED", f"submodule unsupported: {path}")
        rows.append({"path": relpath(path), "mode": mode, "index_oid": oid})
    return rows


def untracked(repo: Path) -> list[str]:
    return sorted(relpath(p) for p in split_z(git(repo, ["ls-files", "--others", "--exclude-standard", "-z"])))


def execution_role(path: str, policy: dict[str, Any]) -> str:
    return "review-only" if any(fnmatch.fnmatchcase(path, pattern) for pattern in policy.get("execution_excludes", [])) else "execution-input"


def file_row(repo: Path, path: str, mode: str, policy: dict[str, Any]) -> dict[str, Any]:
    full = repo / Path(path)
    if full.is_symlink():
        raise ToolError("BLOCKED", f"symlink unsupported: {path}")
    if not full.exists():
        return {"path": path, "mode": mode, "role": execution_role(path, policy),
                "present": False, "bytes": None, "sha256": None}
    if not full.is_file():
        raise ToolError("BLOCKED", f"unsupported non-file input: {path}")
    data = full.read_bytes()
    return {"path": path, "mode": mode, "role": execution_role(path, policy),
            "present": True, "bytes": len(data), "sha256": hash_bytes(data)}


def effective_worktree_mode(path: Path, indexed_mode: str | None) -> str:
    """Return the execution/review mode without encoding index membership."""
    if path.is_file() and os.name != "nt" and path.stat().st_mode & 0o111:
        return "100755"
    return "100755" if os.name == "nt" and indexed_mode == "100755" else "100644"


def identity_file_row(repo: Path, row: dict[str, Any]) -> dict[str, Any]:
    indexed = row["mode"] if row["mode"] != "untracked" else None
    return {"path": row["path"], "mode": effective_worktree_mode(repo / row["path"], indexed),
            "present": row["present"], "bytes": row["bytes"], "sha256": row["sha256"]}


def snapshot(repo: Path, policy: dict[str, Any], command: Sequence[str] | None = None,
             environment: dict[str, str] | None = None) -> dict[str, Any]:
    repo = repo_root(repo)
    captured = now()
    repository = repository_identity(repo)
    indexed = tracked(repo)
    known = {row["path"] for row in indexed}
    files = [file_row(repo, row["path"], row["mode"], policy) for row in indexed]
    files += [file_row(repo, path, "untracked", policy) for path in untracked(repo) if path not in known]
    files.sort(key=lambda row: row["path"].encode("utf-8", "surrogateescape"))
    result = {
        **evidence_envelope(repo, policy, "loom.execution-input", created_utc=captured),
        "repo": str(repo),
        "head": repository["head_object_id"],
        "branch": git(repo, ["branch", "--show-current"]).decode().strip(),
        "object_format": repository["git_object_format"],
        "index_sha256": repository["current_index_sha256"], "status": status(repo), "files": files,
        "command": list(command or []), "environment": dict(sorted((environment or {}).items())),
    }
    execution = [identity_file_row(repo, row) for row in files if row["role"] == "execution-input"]
    repository_state = {"repository_identity": repository, "status": result["status"], "files": files}
    result["repository_state_identity"] = hash_bytes(canonical_json(repository_state))
    execution_input = {
        "toolkit_version": result["toolkit_version"],
        "toolkit_source_identity": result["toolkit_source_identity"],
        "policy_version": result["policy_version"],
        "policy_sha256": result["policy_sha256"],
        "files": execution,
        "command": result["command"],
        "environment": result["environment"],
        "execution_runtime_identity": execution_runtime_identity(repo, result["command"]),
    }
    result["execution_runtime_identity"] = execution_input["execution_runtime_identity"]
    result["execution_input_identity"] = hash_bytes(canonical_json(execution_input))
    recheck = [(row["path"], hash_file(repo / Path(row["path"])) if (repo / Path(row["path"])).is_file() else None)
               for row in files]
    if recheck != [(row["path"], row["sha256"]) for row in files]:
        raise ToolError("STALE", "SOURCE_CHANGED_DURING_CAPTURE")
    if repository_identity(repo)["worktree_identity_sha256"] != repository["worktree_identity_sha256"]:
        raise ToolError("STALE", "REPOSITORY_CHANGED")
    return result


def _status_paths(repo: Path) -> dict[str, set[str]]:
    def names(args: list[str]) -> set[str]:
        return {relpath(path) for path in split_z(git(repo, args))}
    return {
        "staged": names(["diff", "--cached", "--name-only", "-z"]),
        "unstaged": names(["diff", "--name-only", "-z"]),
        "untracked": set(untracked(repo)),
    }


def preservation_capture(repo: Path, policy: dict[str, Any], protected: list[str]) -> dict[str, Any]:
    repo = repo_root(repo)
    categories = _status_paths(repo)
    dirty = sorted(set().union(*categories.values()), key=lambda item: item.encode("utf-8", "surrogateescape"))
    protected_paths = sorted({relpath(path) for path in protected})
    rows = []
    index_rows = {row["path"]: row for row in tracked(repo)}
    for path in sorted(set(dirty) | set(protected_paths)):
        full = repo / Path(path)
        index_entry = index_rows.get(path)
        index_bytes = git(repo, ["show", f":{path}"], check=False) if index_entry else None
        rows.append({
            "path": path,
            "categories": [name for name, paths in categories.items() if path in paths],
            "worktree_present": full.is_file(),
            "worktree_sha256": hash_file(full) if full.is_file() else None,
            "worktree_bytes": full.stat().st_size if full.is_file() else None,
            "index": index_entry,
            "index_blob_sha256": hash_bytes(index_bytes) if index_bytes is not None else None,
            "index_blob_bytes": len(index_bytes) if index_bytes is not None else None,
            "protected": path in protected_paths,
        })
    return {
        **evidence_envelope(repo, policy, "loom.preservation-baseline"),
        "state": "PASSED",
        "snapshot": snapshot(repo, policy),
        "dirty_files": rows,
        "authorized_paths": [],
    }


def preservation_check(repo: Path, policy: dict[str, Any], baseline_path: Path,
                       authorized: list[str]) -> dict[str, Any]:
    try:
        baseline = json.loads(baseline_path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise ToolError("BLOCKED", f"cannot read preservation baseline: {exc}") from exc
    repo = repo_root(repo)
    current_repository = repository_identity(repo)
    legacy = baseline.get("schema_version") is None and all(
        key in baseline for key in ("captured_utc", "repo", "head", "index_sha256", "dirty_files"))
    if legacy:
        if Path(baseline["repo"]).resolve() != repo or baseline["head"] != current_repository["head_object_id"]:
            raise ToolError("FAILED", "WRONG_WORKTREE: legacy baseline repository/HEAD changed")
        expected_index = baseline["index_sha256"].casefold()
    else:
        # Preservation-v1 contains the same byte/index fields used here; supporting
        # it keeps pre-tooling baselines usable without reinterpreting v1 receipts.
        require_schema(baseline, "loom.preservation-baseline", {1, SCHEMA_VERSION})
        expected_repository = baseline["repository_identity"]
        for key in ("resolved_toplevel", "resolved_git_dir", "resolved_git_common_dir", "current_index_path"):
            if current_repository[key] != expected_repository[key]:
                raise ToolError("FAILED", f"WRONG_WORKTREE: {key} changed")
        expected_index = expected_repository["current_index_sha256"].casefold()
    mismatches = []
    for row in baseline["dirty_files"]:
        path = row["path"]
        if matches(path, authorized):
            continue
        full = repo / Path(path)
        expected_present = row.get("worktree_present", True)
        expected_hash = row.get("worktree_sha256", row.get("sha256"))
        present = full.is_file()
        actual = hash_file(full) if present else None
        if present != expected_present or (actual or "").casefold() != (expected_hash or "").casefold():
            mismatches.append(path)
    if mismatches:
        raise ToolError("FAILED", f"PRESERVATION_FAILURE: {mismatches}")
    if current_repository["current_index_sha256"].casefold() != expected_index:
        raise ToolError("FAILED", "PRESERVATION_FAILURE: Git index changed")
    return {
        **evidence_envelope(repo, policy, "loom.preservation-result"),
        "state": "PASSED",
        "baseline": str(baseline_path.resolve()),
        "preserved_dirty_files": len(baseline["dirty_files"]),
        "baseline_format": "pre-tooling-legacy" if legacy else f"schema-v{baseline['schema_version']}",
        "authorized_paths": authorized,
        "mismatches": [],
    }


def extract_heading(text: str, heading: str) -> str | None:
    lines = text.replace("\r\n", "\n").replace("\r", "\n").splitlines()
    for index, line in enumerate(lines):
        if line.startswith("#") and heading.casefold() in line.casefold():
            level = len(line) - len(line.lstrip("#")); end = index + 1
            while end < len(lines):
                candidate = lines[end]
                if candidate.startswith("#") and len(candidate) - len(candidate.lstrip("#")) <= level:
                    break
                end += 1
            return "\n".join(lines[index:end]).strip() + "\n"
    return None


def context(repo: Path, policy: dict[str, Any], lane: str, topic: str | None) -> dict[str, Any]:
    lane_policy = policy["lanes"].get(lane)
    if not lane_policy:
        raise ToolError("BLOCKED", f"unknown lane: {lane}")
    citations = []
    for route in lane_policy["authority"]:
        path = repo / route["path"]
        if not path.is_file():
            citations.append({**route, "status": "SOURCE_EVIDENCE_REQUIRED"}); continue
        actual = hash_file(path); clause = extract_heading(path.read_text(encoding="utf-8"), route["heading"])
        citations.append({**route, "actual_sha256": actual,
                          "status": "CURRENT" if actual == route["sha256"] and clause else "STALE",
                          "clause": clause[:6000] if clause else None})
    state = "PASSED" if all(row["status"] == "CURRENT" for row in citations) else "STALE"
    return {**evidence_envelope(repo, policy, "loom.authority-routing"),
            "state": state, "lane": lane, "topic": topic, "active_brief": lane_policy["active_brief"],
            "stop_rules": lane_policy["stop_rules"], "citations": citations}


def package_provenance(path: Path) -> dict[str, Any]:
    files = archive_files(path)
    try:
        value = json.loads(files["PROVENANCE.json"])
    except (KeyError, json.JSONDecodeError) as exc:
        raise ToolError("FAILED", f"invalid package provenance: {exc}") from exc
    require_schema(value, "loom.review-package-provenance")
    return value


def expected_reviewed_tree(repo: Path, package_path: Path, base: str) -> str:
    files = archive_files(package_path)
    with tempfile.TemporaryDirectory(prefix="loom-reviewed-tree-") as temp:
        root = Path(temp)
        temporary_index = root / "index"
        patch = root / "review.patch"
        patch.write_bytes(files["PATCH.diff"])
        env = {"GIT_INDEX_FILE": str(temporary_index)}
        git(repo, ["read-tree", base], env=env)
        apply_args = ["apply", "--binary", "--cached", "--whitespace=nowarn", str(patch)]
        git(repo, [*apply_args[:2], "--check", *apply_args[2:]], env=env)
        git(repo, apply_args, env=env)
        return git(repo, ["write-tree"], env=env).decode().strip()


def validate_review_decision(path: Path | None, package_path: Path | None,
                             repo: Path, expected_task_paths: list[str],
                             expected_base: str | None) -> dict[str, Any]:
    if path is None or package_path is None or expected_base is None:
        return {"state": "NOT_RUN", "reason": "APPROVAL_EVIDENCE_UNAVAILABLE"}
    try:
        value = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise ToolError("BLOCKED", f"invalid review-decision artifact: {exc}") from exc
    require_schema(value, "loom.review-decision")
    provenance = value.get("reviewer_provenance") or {}
    if value.get("decision") != "GO" or provenance.get("type") in {None, "codex-self-review", "self-review"}:
        raise ToolError("BLOCKED", "approval artifact is not an independent GO decision")
    check = package_verify(package_path, repo, expected_task_paths, expected_base)
    if value.get("package_identity") != check["archive_sha256"]:
        raise ToolError("STALE_APPROVAL", "STALE_APPROVAL: decision does not bind supplied package identity")
    if value.get("review_subject_identity") != check["review_subject_identity"]:
        raise ToolError("STALE_APPROVAL", "STALE_APPROVAL: decision does not bind review subject")
    return {"state": "PASSED", "path": str(path.resolve()), "decision": "GO",
            "review_subject_identity": value["review_subject_identity"],
            "package_identity": value.get("package_identity"), "package": str(package_path.resolve()),
            "reviewer_provenance": provenance}


def reviewed_commit_binding(repo: Path, package_path: Path, approval: dict[str, Any],
                            expected_task_paths: list[str], expected_base: str) -> dict[str, Any]:
    if approval.get("state") != "PASSED":
        return {"state": approval.get("state", "NOT_RUN"), "reason": "approval unavailable"}
    check = package_verify(package_path, repo, expected_task_paths, expected_base)
    if status(repo):
        return {"state": "BLOCKED", "reason": "worktree is not clean"}
    head = git(repo, ["rev-parse", "HEAD"]).decode().strip()
    ancestor = run(["git", "merge-base", "--is-ancestor", expected_base, head], repo, check=False)
    if ancestor.returncode:
        return {"state": "STALE_APPROVAL", "reason": "approved base is not an ancestor of HEAD"}
    provenance = package_provenance(package_path)
    mismatches = []
    for row in provenance["changes"]:
        old, new = row.get("old_path"), row.get("path")
        if new:
            mode, _, data = base_blob(repo, head, new)
            if data is None or hash_bytes(data) != row.get("post_sha256") or mode != row.get("post_mode"):
                mismatches.append(new)
        if old and (new is None or old != new):
            old_mode, _, old_data = base_blob(repo, head, old)
            if old_data is not None or old_mode is not None:
                mismatches.append(old)
    if mismatches:
        return {"state": "STALE_APPROVAL", "reason": "approved postimage mismatch",
                "mismatches": sorted(set(mismatches))}
    expected_tree = expected_reviewed_tree(repo, package_path, expected_base)
    current_tree = git(repo, ["rev-parse", "HEAD^{tree}"]).decode().strip()
    if current_tree != expected_tree:
        return {"state": "STALE_APPROVAL", "reason": "HEAD contains unreviewed committed changes",
                "expected_reviewed_tree": expected_tree, "current_head_tree": current_tree}
    payload = {"domain": "loom.reviewed-commit-binding.v1", "head": head,
               "expected_base": expected_base, "package_digest": check["archive_sha256"],
               "review_subject_identity": check["review_subject_identity"],
               "expected_reviewed_tree": expected_tree}
    return {"state": "PASSED", **payload,
            "reviewed_commit_binding": hash_bytes(canonical_json(payload))}


def freeze_prerequisite_states(snap: dict[str, Any], approval: dict[str, Any],
                               binding: dict[str, Any], receipts_state: str = "NOT_RUN") -> dict[str, dict[str, Any]]:
    approval_state = approval.get("state", "NOT_RUN")
    return {
        "clean_worktree": {"state": "PASSED" if not snap["status"] else "BLOCKED",
                           "dirty_path_count": len(snap["status"])},
        "current_receipts": {"state": receipts_state},
        "independent_review_decision": approval,
        "approved_package_subject_match": {"state": approval_state,
                                             "review_subject_identity": approval.get("review_subject_identity")},
        "reviewed_commit_binding": binding,
    }


def verify_plan(repo: Path, policy: dict[str, Any], lane: str, profile: str,
                review_decision: Path | None = None,
                review_package: Path | None = None, expected_task_paths: list[str] | None = None,
                expected_base: str | None = None) -> dict[str, Any]:
    lane_policy = policy["lanes"].get(lane)
    if not lane_policy or profile not in lane_policy["profiles"]:
        raise ToolError("BLOCKED", f"unknown lane/profile: {lane}/{profile}")
    commands = [{"id": name, **policy["commands"][name]} for name in lane_policy["profiles"][profile]]
    snap = snapshot(repo, policy)
    changed = [line[3:] for line in snap["status"] if len(line) > 3]
    warnings = []
    if profile == "edit" and any(not p.startswith(("tools/codex/", "docs/tooling/", ".agents/skills/")) for p in changed):
        warnings.append("shared/compiler changes exist; edit is not a submission profile")
    approval = None
    binding = {"state": "NOT_RUN", "reason": "approval/package unavailable"}
    if profile == "freeze-check":
        try:
            approval = validate_review_decision(review_decision, review_package, repo,
                                                expected_task_paths or [], expected_base)
            if approval.get("state") == "PASSED":
                binding = reviewed_commit_binding(repo, review_package, approval,
                                                  expected_task_paths or [], expected_base)
        except ToolError as exc:
            prerequisite_state = "STALE_APPROVAL" if exc.state == "STALE_APPROVAL" else "BLOCKED"
            approval = {"state": prerequisite_state, "reason": str(exc)}
            binding = {"state": prerequisite_state, "reason": str(exc)}
    prerequisites = freeze_prerequisite_states(snap, approval, binding) if profile == "freeze-check" else {}
    state = ("PASSED" if profile != "freeze-check" or
             all(row["state"] == "PASSED" for row in prerequisites.values()) else "BLOCKED")
    return {**evidence_envelope(repo, policy, "loom.verification-plan"),
            "state": state, "lane": lane, "profile": profile, "commands": commands,
            "freeze_prerequisites": lane_policy.get("freeze_prerequisites", []) if profile == "freeze-check" else [],
            "execution_input_identity": snap["execution_input_identity"],
            "repository_state_identity": snap["repository_state_identity"],
            "changed_paths": changed, "warnings": warnings, "review_decision": approval,
            "reviewed_commit_binding": binding,
            "freeze_prerequisite_states": prerequisites}


TEST_LINE = re.compile(r"^(?P<name>.+): test$")
RESULT_LINE = re.compile(r"test result: (?P<status>ok|FAILED)\. (?P<passed>\d+) passed; (?P<failed>\d+) failed; (?P<ignored>\d+) ignored; (?P<measured>\d+) measured; (?P<filtered>\d+) filtered out")


def parse_test_list(data: bytes) -> list[str]:
    return [match.group("name") for line in data.decode("utf-8", "replace").splitlines()
            if (match := TEST_LINE.match(line.strip()))]


def parse_test_results(data: bytes) -> dict[str, Any]:
    rows = [{key: int(match.group(key)) for key in ("passed", "failed", "ignored", "measured", "filtered")}
            for match in RESULT_LINE.finditer(data.decode("utf-8", "replace"))]
    return {"parsed": bool(rows), "suites": rows}


def verify_run(repo: Path, policy: dict[str, Any], lane: str, profile: str, artifacts: Path,
               timeout_seconds: float | None = None, review_decision: Path | None = None,
               review_package: Path | None = None, expected_task_paths: list[str] | None = None,
               expected_base: str | None = None) -> dict[str, Any]:
    plan = verify_plan(repo, policy, lane, profile, review_decision, review_package,
                       expected_task_paths, expected_base)
    if profile == "freeze-check":
        blockers = {name: row for name, row in plan["freeze_prerequisite_states"].items()
                    if name != "current_receipts" and row["state"] != "PASSED"}
        if blockers:
            return {**evidence_envelope(repo, policy, "loom.verification-result"),
                    "state": "BLOCKED", "lane": lane, "profile": profile,
                    "freeze_prerequisite_states": plan["freeze_prerequisite_states"],
                    "results": [], "omitted": [row["id"] for row in plan["commands"]]}
    run_id = uuid.uuid4().hex
    artifacts.mkdir(parents=True, exist_ok=False)
    env = {key: str(value) for key, value in policy.get("environment", {}).items()}
    initial = snapshot(repo, policy)
    results = []
    summary = {**evidence_envelope(repo, policy, "loom.verification-result"), "run_id": run_id,
               "state": "IN_PROGRESS", "lane": lane, "profile": profile, "results": [],
               "omitted": [row["id"] for row in plan["commands"]], "review_decision": plan["review_decision"]}
    write_json(artifacts / "RUN_SUMMARY.json", summary)
    for command in plan["commands"]:
        selected = None; discovery = None
        receipt_path = artifacts / f"{len(results):02d}-{command['id']}.receipt.json"
        receipt = {**evidence_envelope(repo, policy, "loom.run-receipt"), "run_id": run_id,
                   "command_id": command["id"], "argv": command["argv"], "cwd": str(repo),
                   "state": "IN_PROGRESS", "environment": env, "timeout_seconds":
                   command.get("timeout_seconds", timeout_seconds)}
        write_json(receipt_path, receipt)
        if command.get("list_argv"):
            discovery_before = snapshot(repo, policy, command["list_argv"], env)
            listed = execute_captured(command["list_argv"], repo, env,
                                      command.get("discovery_timeout_seconds", timeout_seconds))
            discovery_after = snapshot(repo, policy, command["list_argv"], env)
            selected = parse_test_list(listed["stdout"] + listed["stderr"])
            discovery = {"argv": command["list_argv"], "state": listed["state"],
                         "exit_code": listed["exit_code"],
                         "input_identity": discovery_before["execution_input_identity"],
                         "input_after": discovery_after["execution_input_identity"],
                         "repository_state_before": discovery_before["repository_state_identity"],
                         "repository_state_after": discovery_after["repository_state_identity"],
                         "discovered_full_test_names": selected}
            required = command.get("required_test_substrings", [])
            if listed["state"] != "FINISHED" or listed["exit_code"] or \
                    discovery_before["repository_state_identity"] != discovery_after["repository_state_identity"] or \
                    discovery_before["execution_input_identity"] != discovery_after["execution_input_identity"] or \
                    not selected or any(not any(token in name for name in selected) for token in required):
                receipt.update({"state": "FAILED" if listed["state"] == "FINISHED" else listed["state"],
                                "ended": now(), "test_discovery": discovery})
                write_json(receipt_path, receipt); results.append(receipt); break
        before = snapshot(repo, policy, command["argv"], env)
        if discovery and (discovery["input_identity"] != before["execution_input_identity"] or
                          discovery["repository_state_after"] != before["repository_state_identity"]):
            receipt.update({"state": "STALE", "ended": now(), "test_discovery": discovery})
            write_json(receipt_path, receipt); results.append(receipt); break
        started = now(); start = time.monotonic()
        executed = execute_captured(command["argv"], repo, env, command.get("timeout_seconds", timeout_seconds))
        output = executed["stdout"] + executed["stderr"]
        partial = artifacts / f"{len(results):02d}-{command['id']}.log.partial"
        atomic_write(partial, output)
        log = partial.with_suffix("")
        os.replace(partial, log)
        after = snapshot(repo, policy, command["argv"], env)
        state = executed["state"]
        if state == "FINISHED":
            state = "PASSED" if executed["exit_code"] == 0 else "FAILED"
        if (before["execution_input_identity"] != after["execution_input_identity"] or
                before["repository_state_identity"] != after["repository_state_identity"]):
            state = "STALE"
        if command.get("require_empty_stdout") and executed["stdout"]:
            state = "FAILED"
        parsed = parse_test_results(output) if command["kind"].startswith("cargo-test") else {"parsed": True, "suites": []}
        if command["kind"].startswith("cargo-test") and not parsed["parsed"] and state == "PASSED":
            state = "UNPARSED"
        receipt.update({"started": started, "ended": now(), "elapsed_seconds": round(time.monotonic() - start, 6),
                        "exit_code": executed["exit_code"], "state": state, "selected_tests": selected,
                        "test_discovery": discovery, "test_results": parsed,
                        "input_before": before["execution_input_identity"], "input_after": after["execution_input_identity"],
                        "repository_state_before": before["repository_state_identity"],
                        "repository_state_after": after["repository_state_identity"], "log_path": str(log),
                        "log_complete": True, "log_sha256": hash_bytes(output),
                        "warnings": [line for line in output.decode("utf-8", "replace").splitlines()
                                     if "warning:" in line.lower()]})
        write_json(receipt_path, receipt); results.append(receipt)
        if state != "PASSED":
            break
    state = ("PASSED" if len(results) == len(plan["commands"]) and
             all(r["state"] == "PASSED" for r in results) else
             (results[-1]["state"] if results else "ABORTED"))
    final_snapshot = snapshot(repo, policy)
    if initial["repository_state_identity"] != final_snapshot["repository_state_identity"] and state == "PASSED":
        state = "STALE"
    summary.update({"state": state, "results": results,
                    "omitted": [row["id"] for row in plan["commands"][len(results):]], "ended": now()})
    if profile == "freeze-check":
        approval = plan["review_decision"]
        binding = (reviewed_commit_binding(repo, review_package, approval,
                                           expected_task_paths or [], expected_base)
                   if approval.get("state") == "PASSED" else plan["reviewed_commit_binding"])
        prerequisites = freeze_prerequisite_states(final_snapshot, approval, binding,
                                                    "PASSED" if state == "PASSED" else state)
        summary["freeze_prerequisite_states"] = prerequisites
        if not all(row["state"] == "PASSED" for row in prerequisites.values()):
            summary["state"] = "BLOCKED" if state == "PASSED" else state
    write_json(artifacts / "RUN_SUMMARY.json", summary)
    return summary


def choose_dependencies(packages: list[dict[str, Any]], resolved: set[str], name: str,
                        version: str | None, source: str | None) -> list[dict[str, Any]]:
    matches = [pkg for pkg in packages if pkg["id"] in resolved and pkg["name"] == name]
    if version:
        matches = [pkg for pkg in matches if pkg["version"] == version]
    if source:
        matches = [pkg for pkg in matches if (pkg.get("source") or "path") == source]
    return matches


def dependency(repo: Path, name: str, version: str | None, source: str | None,
               features: list[str], target: str | None, file: str | None,
               symbol: str | None) -> dict[str, Any]:
    argv = ["cargo", "metadata", "--format-version", "1", "--locked", "--offline"]
    if features:
        argv += ["--features", ",".join(features)]
    if target:
        argv += ["--filter-platform", target]
    result = run(argv, repo, check=False)
    if result.returncode:
        raise ToolError("BLOCKED", "SOURCE_UNAVAILABLE_OFFLINE: " + result.stderr.decode("utf-8", "replace")[-2000:])
    try:
        metadata = json.loads(result.stdout)
    except json.JSONDecodeError as exc:
        raise ToolError("FAILED", f"unparseable cargo metadata: {exc}") from exc
    resolved = {node["id"] for node in (metadata.get("resolve") or {}).get("nodes", [])}
    matches = choose_dependencies(metadata["packages"], resolved, name, version, source)
    candidates = [{"id": pkg["id"], "name": pkg["name"], "version": pkg["version"],
                   "source": pkg.get("source") or "path", "manifest_path": pkg["manifest_path"]}
                  for pkg in matches]
    if len(matches) != 1:
        policy = load_policy()
        return {**evidence_envelope(repo, policy, "loom.dependency-source"),
                "state": "BLOCKED", "reason": "AMBIGUOUS" if matches else "SOURCE_UNAVAILABLE_OFFLINE",
                "candidates": candidates}
    package = matches[0]; root = Path(package["manifest_path"]).parent.resolve()
    requested = (root / file).resolve() if file else Path(package["manifest_path"]).resolve()
    if not requested.is_relative_to(root) or not requested.is_file():
        raise ToolError("BLOCKED", f"requested dependency file unavailable: {file}")
    data = requested.read_bytes(); excerpt = None; limitation = None
    if symbol:
        lines = data.decode("utf-8", "replace").splitlines()
        hits = [index for index, line in enumerate(lines) if re.search(rf"\b{re.escape(symbol)}\b", line)]
        if len(hits) == 1:
            lo, hi = max(0, hits[0] - 8), min(len(lines), hits[0] + 24)
            excerpt = {"start_line": lo + 1, "end_line": hi, "text": "\n".join(lines[lo:hi])}
        else:
            limitation = f"symbol matches={len(hits)}; macro/cfg resolution not attempted"
    policy = load_policy()
    return {**evidence_envelope(repo, policy, "loom.dependency-source"),
            "state": "PASSED", "package": candidates[0], "features": features, "target": target,
            "local_path": str(requested), "sha256": hash_bytes(data), "excerpt": excerpt,
            "limitation": limitation}


PATTERNS = {
    "owned-copy": re.compile(r"\.(?:clone|cloned|to_vec)\s*\("),
    "canonical-emission": re.compile(r"(?:extend_from_slice|canonical_bytes|write_(?:u|len|tag))\s*\("),
    "explicit-equality": re.compile(r"(?:compare_bytes|canonical_bytes\(\)\s*[!=]=|==\s*.*canonical_bytes)"),
    "observer-propagation": re.compile(r"(?:observe|observer|precharge|census)"),
}


def enclosing_function(lines: list[str], index: int) -> str | None:
    pattern = re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?fn\s+([A-Za-z0-9_]+)")
    for cursor in range(index, -1, -1):
        if match := pattern.match(lines[cursor]):
            return match.group(1)
    return None


def inspection(repo: Path, scopes: list[str], policy: dict[str, Any]) -> dict[str, Any]:
    rows = []
    for scope in scopes:
        root = (repo / scope).resolve()
        if not root.is_relative_to(repo) or not root.exists():
            raise ToolError("BLOCKED", f"invalid inspection scope: {scope}")
        paths = [root] if root.is_file() else sorted(root.rglob("*.rs"))
        for path in paths:
            if path.is_symlink() or not path.is_file():
                continue
            data = path.read_bytes(); lines = data.decode("utf-8", "replace").splitlines()
            relative = path.relative_to(repo).as_posix(); source_hash = hash_bytes(data)
            for index, line in enumerate(lines):
                for kind, pattern in PATTERNS.items():
                    if pattern.search(line):
                        function = enclosing_function(lines, index)
                        key = hash_bytes(f"{relative}\0{function}\0{index + 1}\0{kind}".encode())[:16]
                        rows.append({"finding_id": f"INV-{key}", "path": relative, "function": function,
                                     "line_start": index + 1, "line_end": index + 1, "operation": kind,
                                     "source_sha256": source_hash, "operand": "UNRESOLVED",
                                     "reachable_observed_caller": "UNRESOLVED", "status": "SOURCE_EVIDENCE_REQUIRED",
                                     "limitation": "lexical candidate only; caller/type/precharge need source review"})
    rows.sort(key=lambda row: (row["path"], row["line_start"], row["operation"]))
    return {**evidence_envelope(repo, policy, "loom.inspection-inventory"),
            "state": "PASSED", "repository_state_identity": snapshot(repo, policy)["repository_state_identity"],
            "scopes": scopes, "candidates": rows, "limitations": ["regex inventory is not a coverage proof"]}


def change_records(repo: Path, base: str) -> list[dict[str, Any]]:
    tokens = split_z(git(repo, ["diff", "--name-status", "-z", "--find-renames", base, "--"]))
    records = []; index = 0
    while index < len(tokens):
        status_code = tokens[index]; index += 1; code = status_code[0]
        if code in "RC":
            old, new = relpath(tokens[index]), relpath(tokens[index + 1]); index += 2
            records.append({"status": code, "score": status_code[1:], "old_path": old, "path": new})
        else:
            path = relpath(tokens[index]); index += 1
            records.append({"status": code, "old_path": path if code != "A" else None,
                            "path": None if code == "D" else path})
    known = {row["path"] for row in records if row.get("path")}
    records += [{"status": "A", "old_path": None, "path": path, "untracked": True}
                for path in untracked(repo) if path not in known]
    return records


def matches(path: str, patterns: list[str]) -> bool:
    return any(fnmatch.fnmatchcase(path, pattern) for pattern in patterns)


def select_changes(records: list[dict[str, Any]], include: list[str], exclude: list[str]) -> tuple[list[dict[str, Any]], list[str]]:
    selected = []; excluded = []
    for record in records:
        paths = [path for path in (record.get("old_path"), record.get("path")) if path]
        included = any(matches(path, include) for path in paths)
        omitted = any(matches(path, exclude) for path in paths)
        if included and omitted:
            raise ToolError("FAILED", f"both included and excluded: {paths}")
        if included:
            selected.append(record)
        elif omitted:
            excluded.extend(paths)
        else:
            raise ToolError("FAILED", f"dirty path unclassified: {paths}")
    return selected, sorted(set(excluded))


def base_blob(repo: Path, base: str, path: str) -> tuple[str | None, str | None, bytes | None]:
    result = run(["git", "ls-tree", base, "--", path], repo, check=False)
    if not result.stdout:
        return None, None, None
    meta, _ = result.stdout.split(b"\t", 1); mode, kind, oid = meta.decode().split()
    if kind != "blob":
        raise ToolError("BLOCKED", f"unsupported base object {kind}: {path}")
    return mode, oid, git(repo, ["cat-file", "blob", oid])


def check_attributes(repo: Path, paths: list[str]) -> None:
    if not paths:
        return
    payload = b"\0".join(path.encode("utf-8", "surrogateescape") for path in paths) + b"\0"
    values = split_z(run(["git", "check-attr", "-z", "filter", "working-tree-encoding", "--stdin"],
                         repo, input_bytes=payload).stdout)
    for index in range(0, len(values), 3):
        path, attribute, value = values[index:index + 3]
        if value not in {"unspecified", "unset"}:
            raise ToolError("BLOCKED", f"unsupported Git attribute {attribute}={value}: {path}")


def build_patch(repo: Path, base: str, records: list[dict[str, Any]], scratch: Path) -> tuple[bytes, dict[str, str]]:
    temporary_index = scratch / "index"; env = {"GIT_INDEX_FILE": str(temporary_index)}
    git(repo, ["read-tree", base], env=env)
    paths = sorted(set(path for row in records for path in (row.get("old_path"), row.get("path")) if path))
    git(repo, ["add", "-A", "--", *paths], env=env)
    patch = git(repo, ["diff", "--cached", "--binary", "--full-index", "--find-renames", "--no-ext-diff",
                       "--no-textconv", base, "--", *paths], env=env)
    if not patch:
        raise ToolError("FAILED", "selected changes produced empty patch")
    for row in records:
        if path := row.get("path"):
            if git(repo, ["show", f":{path}"], env=env) != (repo / Path(path)).read_bytes():
                raise ToolError("BLOCKED", f"UNSUPPORTED_FILTER_OR_EOL_TRANSFORM: {path}")
    modes = {}
    for token in split_z(git(repo, ["ls-files", "-s", "-z", "--", *paths], env=env)):
        meta, path = token.split("\t", 1); mode, _, stage = meta.split()
        if stage != "0":
            raise ToolError("BLOCKED", f"unmerged temporary index entry: {path}")
        modes[relpath(path)] = mode
    return patch, modes


def zip_write(archive: zipfile.ZipFile, name: str, data: bytes) -> None:
    info = zipfile.ZipInfo(name, FIXED_ZIP_TIME); info.create_system = 3
    info.external_attr = 0o100644 << 16; info.compress_type = zipfile.ZIP_DEFLATED
    archive.writestr(info, data, compresslevel=9)


def review_subject_payload(changes: Sequence[dict[str, Any]],
                           evidence: Sequence[dict[str, Any]]) -> dict[str, Any]:
    change_rows = [{key: row.get(key) for key in
                    ("old_path", "path", "pre_mode", "pre_sha256", "post_mode", "post_sha256")}
                   for row in changes]
    change_rows.sort(key=lambda row: canonical_json(row))
    evidence_rows = [{"package_path": row["path"],
                      "repository_path": row.get("repository_path"),
                      "role": row.get("role", "execution-receipt"),
                      "mode": row.get("mode"), "sha256": row["sha256"]}
                     for row in evidence]
    evidence_rows.sort(key=lambda row: canonical_json(row))
    return {"domain": "loom.review-subject.v1", "changes": change_rows,
            "required_evidence": evidence_rows}


def review_subject_identity(changes: Sequence[dict[str, Any]],
                            evidence: Sequence[dict[str, Any]]) -> str:
    return hash_bytes(canonical_json(review_subject_payload(changes, evidence)))


def parse_evidence_specs(specs: Sequence[str]) -> list[tuple[str, str]]:
    parsed = []
    for spec in specs:
        role, path = "review-authority", spec
        if "=" in spec:
            candidate_role, candidate_path = spec.split("=", 1)
            if re.fullmatch(r"[a-z0-9][a-z0-9._-]*", candidate_role):
                role, path = candidate_role, candidate_path
        if not re.fullmatch(r"[a-z0-9][a-z0-9._-]*", role):
            raise ToolError("BLOCKED", f"invalid evidence role: {role!r}")
        parsed.append((role, relpath(path)))
    if len({path for _, path in parsed}) != len(parsed):
        raise ToolError("BLOCKED", "duplicate evidence repository path")
    return parsed


def package_build(repo: Path, base: str, output: Path, include: list[str], exclude: list[str],
                  receipts: list[Path], evidence_specs: Sequence[str] = ()) -> dict[str, Any]:
    repo = repo_root(repo)
    policy = load_policy()
    if not include:
        raise ToolError("BLOCKED", "explicit task path allowlist is required")
    base = git(repo, ["rev-parse", f"{base}^{{commit}}"]).decode().strip()
    before = snapshot(repo, policy)
    records, excluded = select_changes(change_records(repo, base), include, exclude)
    if not records:
        raise ToolError("FAILED", "no selected changes")
    paths = sorted(set(path for row in records for path in (row.get("old_path"), row.get("path")) if path))
    check_attributes(repo, paths)
    with tempfile.TemporaryDirectory(prefix="loom-package-build-") as temp:
        patch, post_modes = build_patch(repo, base, records, Path(temp))
    files: dict[str, bytes] = {"PATCH.diff": patch}; changes = []
    for row in records:
        old, new = row.get("old_path"), row.get("path")
        pre_mode = pre_oid = None; pre = None
        if old:
            pre_mode, pre_oid, pre = base_blob(repo, base, old)
            if pre is None and row["status"] != "A":
                raise ToolError("FAILED", f"missing base blob: {old}")
        post = None
        if new:
            full = repo / Path(new)
            if full.is_symlink() or not full.is_file():
                raise ToolError("BLOCKED", f"unsupported postimage: {new}")
            post = full.read_bytes()
        change = {**row, "pre_mode": pre_mode, "pre_oid": pre_oid,
                  "pre_sha256": hash_bytes(pre) if pre is not None else None,
                  "post_mode": post_modes.get(new) if post is not None else None,
                  "post_sha256": hash_bytes(post) if post is not None else None}
        changes.append(change)
        if pre is not None:
            files[f"preimages/{old}"] = pre
        if post is not None:
            files[f"postimages/{new}"] = post
        if new is None and old:
            files[f"tombstones/{old}.json"] = canonical_json({"path": old, "status": "deleted"})
    receipt_rows = []
    for receipt in receipts:
        data = receipt.read_bytes()
        try:
            parsed = json.loads(data)
        except json.JSONDecodeError as exc:
            raise ToolError("FAILED", f"invalid receipt {receipt}: {exc}") from exc
        require_schema(parsed, "loom.run-receipt")
        if parsed.get("state") not in COMPLETE_RECEIPT_STATES:
            raise ToolError("BLOCKED", f"incomplete required receipt {receipt}: {parsed.get('state')}")
        name = f"receipts/{receipt.name}"; files[name] = data
        receipt_rows.append({"path": name, "role": "execution-receipt",
                             "state": parsed.get("state"), "input_after": parsed.get("input_after"),
                             "mode": None, "sha256": hash_bytes(data)})
    evidence_rows = []
    dirty_paths = set().union(*_status_paths(repo).values())
    changed_paths = {path for row in records for path in (row.get("old_path"), row.get("path")) if path}
    for role, repository_path in parse_evidence_specs(evidence_specs):
        if repository_path in dirty_paths or repository_path in changed_paths:
            raise ToolError("BLOCKED", f"required evidence must be unchanged from the review base: {repository_path}")
        mode, _, data = base_blob(repo, base, repository_path)
        full = repo / Path(repository_path)
        if data is None or mode not in {"100644", "100755"} or full.is_symlink() or not full.is_file():
            raise ToolError("BLOCKED", f"required evidence is not a regular base file: {repository_path}")
        if full.read_bytes() != data or effective_worktree_mode(full, mode) != mode:
            raise ToolError("BLOCKED", f"required evidence differs from the review base: {repository_path}")
        package_path = f"evidence/{repository_path}"
        files[package_path] = data
        evidence_rows.append({"path": package_path, "repository_path": repository_path,
                              "role": role, "mode": mode, "sha256": hash_bytes(data)})
    after = snapshot(repo, policy)
    if before["repository_state_identity"] != after["repository_state_identity"]:
        raise ToolError("STALE", "SOURCE_CHANGED_DURING_CAPTURE")
    subject_identity = review_subject_identity(changes, [*receipt_rows, *evidence_rows])
    deterministic_timestamp = git(repo, ["show", "-s", "--format=%cI", base]).decode().strip()
    provenance = {**evidence_envelope(repo, policy, "loom.review-package-provenance",
                                      created_utc=deterministic_timestamp),
                  "creation_timestamp_semantics": "base-commit-committer-time-for-reproducibility",
                  "base_commit": base,
                  "base_object_format": before["object_format"],
                  "repository_state_identity": before["repository_state_identity"],
                  "execution_input_identity": before["execution_input_identity"],
                  "review_subject_identity": subject_identity,
                  "changes": changes, "excluded_dirty_paths": excluded,
                  "task_path_allowlist": include, "task_path_exclusions": exclude,
                  "receipts": receipt_rows, "evidence": evidence_rows,
                  "manifest_self_excluded": True,
                  "archive_hash_external": True, "verification_claim": "NOT_YET_VERIFIED",
                  "archive_implementation": {"format": "zip", "entry_order": "utf8-name-sorted",
                                             "entry_timestamp": "1980-01-01T00:00:00Z",
                                             "compression": "deflate-level-9", "entry_mode": "100644"}}
    files["PROVENANCE.json"] = canonical_json(provenance)
    files["REVIEW_REQUEST.md"] = (
        "# Loom review-package request\n\n"
        f"Base commit: `{base}`\n\n"
        f"Review subject identity: `{subject_identity}`\n\n"
        f"Declared changes: {len(changes)}. Excluded dirty paths: {len(excluded)}. "
        f"Execution receipts: {len(receipt_rows)}. Immutable evidence: {len(evidence_rows)}.\n\n"
        "Verify `MANIFEST.sha256`, `PROVENANCE.json`, every preimage/postimage, "
        "and the complete forward/reverse `PATCH.diff`. This package requests "
        "review only; it does not confer approval, freeze authority, or remote currency.\n"
    ).encode("utf-8")
    files["MANIFEST.sha256"] = b"".join(
        f"{hash_bytes(files[name])} *{name}\n".encode() for name in sorted(files))
    total = sum(len(data) for data in files.values())
    if total > MAX_TOTAL:
        raise ToolError("BLOCKED", f"package exceeds size limit: {total}")
    output.parent.mkdir(parents=True, exist_ok=True)
    sibling = output.with_suffix(output.suffix + ".sha256")
    if output.exists() or sibling.exists():
        raise ToolError("BLOCKED", f"refusing to overwrite package: {output}")
    temporary_output = output.with_name(f".{output.name}.{os.getpid()}.{uuid.uuid4().hex}.tmp")
    try:
        with zipfile.ZipFile(temporary_output, "w") as archive:
            for name in sorted(files):
                zip_write(archive, name, files[name])
        os.replace(temporary_output, output)
    finally:
        temporary_output.unlink(missing_ok=True)
    digest = hash_file(output); atomic_write(sibling, f"{digest} *{output.name}\n".encode("ascii"))
    return {**evidence_envelope(repo, policy, "loom.review-package-build-result"),
            "state": "PASSED", "archive": str(output), "archive_sha256": digest,
            "review_subject_identity": subject_identity, "files": len(files),
            "changes": len(changes), "excluded_dirty_paths": excluded}


def archive_files(path: Path) -> dict[str, bytes]:
    try:
        archive = zipfile.ZipFile(path)
    except (OSError, zipfile.BadZipFile) as exc:
        raise ToolError("FAILED", f"invalid ZIP: {exc}") from exc
    files = {}; folded = set(); total = 0
    with archive:
        for info in archive.infolist():
            name = info.filename
            try:
                name = relpath(name)
            except ToolError as exc:
                raise ToolError("FAILED", f"unsafe archive path: {info.filename}") from exc
            if name.endswith("/"):
                raise ToolError("FAILED", f"unsafe archive path: {name}")
            if name.casefold() in folded:
                raise ToolError("FAILED", f"duplicate/case-colliding path: {name}")
            folded.add(name.casefold())
            mode = (info.external_attr >> 16) & 0o170000
            if mode not in (0, stat.S_IFREG):
                raise ToolError("FAILED", f"unsupported archive kind: {name}")
            if info.file_size > MAX_FILE:
                raise ToolError("FAILED", f"archive member too large: {name}")
            total += info.file_size
            if total > MAX_TOTAL:
                raise ToolError("FAILED", "archive exceeds extraction limit")
            files[name] = archive.read(info)
    return files


def manifest_rows(data: bytes) -> dict[str, str]:
    rows = {}
    for line in data.decode("utf-8").splitlines():
        match = re.fullmatch(r"([0-9a-f]{64}) \*(.+)", line)
        if not match or match.group(2) in rows:
            raise ToolError("FAILED", "malformed or duplicate manifest row")
        rows[match.group(2)] = match.group(1)
    return rows


def write_preimages(root: Path, provenance: dict[str, Any], files: dict[str, bytes]) -> None:
    for row in provenance["changes"]:
        if (old := row.get("old_path")) and row.get("pre_sha256"):
            target = root / Path(old); target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(files[f"preimages/{old}"])


def restore_index_modes(root: Path, provenance: dict[str, Any]) -> None:
    for row in provenance["changes"]:
        old, mode = row.get("old_path"), row.get("pre_mode")
        if old and row.get("pre_sha256") and mode in {"100644", "100755"}:
            target = root / Path(old)
            if os.name != "nt" and target.is_file():
                permissions = target.stat().st_mode
                permissions = ((permissions | 0o111) if mode == "100755"
                               else (permissions & ~0o111))
                target.chmod(permissions)
            git(root, ["update-index", "--chmod=+x" if mode == "100755" else "--chmod=-x", "--", old])


def compare_images(root: Path, provenance: dict[str, Any], post: bool) -> None:
    for row in provenance["changes"]:
        path = row.get("path") if post else row.get("old_path")
        expected = row.get("post_sha256") if post else row.get("pre_sha256")
        if not path:
            continue
        target = root / Path(path)
        if expected is None:
            if target.exists():
                raise ToolError("FAILED", f"deleted path remains: {path}")
        elif not target.is_file() or hash_file(target) != expected:
            raise ToolError("FAILED", f"{'post' if post else 'pre'}image mismatch: {path}")


def package_verify(path: Path, repo: Path | None, expected_task_paths: list[str],
                   expected_base: str) -> dict[str, Any]:
    if not expected_task_paths:
        raise ToolError("BLOCKED", "external expected task scope is required")
    if not re.fullmatch(r"(?:[0-9a-f]{40}|[0-9a-f]{64})", expected_base):
        raise ToolError("BLOCKED", "external expected base must be a full lowercase object ID")
    files = archive_files(path)
    required = {"MANIFEST.sha256", "PROVENANCE.json", "PATCH.diff", "REVIEW_REQUEST.md"}
    if not required <= set(files):
        raise ToolError("FAILED", "required package artifact missing")
    manifest = manifest_rows(files["MANIFEST.sha256"]); expected = set(files) - {"MANIFEST.sha256"}
    if set(manifest) != expected:
        raise ToolError("FAILED", "manifest coverage mismatch")
    for name, digest in manifest.items():
        if hash_bytes(files[name]) != digest:
            raise ToolError("FAILED", f"manifest hash mismatch: {name}")
    try:
        provenance = json.loads(files["PROVENANCE.json"])
    except json.JSONDecodeError as exc:
        raise ToolError("FAILED", f"invalid provenance JSON: {exc}") from exc
    require_schema(provenance, "loom.review-package-provenance")
    if provenance.get("base_commit") != expected_base:
        raise ToolError("FAILED", "embedded base does not match reviewer-supplied expected base")
    if provenance.get("manifest_self_excluded") is not True or provenance.get("archive_hash_external") is not True:
        raise ToolError("FAILED", "circular-hash exclusion missing")
    allowlist = provenance.get("task_path_allowlist")
    if not isinstance(allowlist, list) or not allowlist:
        raise ToolError("FAILED", "missing task path allowlist")
    if sorted(allowlist) != sorted(expected_task_paths):
        raise ToolError("FAILED", "embedded task scope does not match reviewer-supplied scope")
    declared = {"PATCH.diff", "PROVENANCE.json", "REVIEW_REQUEST.md"}
    for row in provenance.get("changes", []):
        old, new = row.get("old_path"), row.get("path")
        for candidate in (old, new):
            if candidate:
                relpath(candidate)
        if old and row.get("pre_sha256"):
            declared.add(f"preimages/{old}")
        if new and row.get("post_sha256"):
            declared.add(f"postimages/{new}")
        if not new and old:
            declared.add(f"tombstones/{old}.json")
    declared.update(row["path"] for row in provenance.get("receipts", []))
    declared.update(row["path"] for row in provenance.get("evidence", []))
    if declared != expected:
        raise ToolError("FAILED", "unexpected/missing artifact relative to provenance")
    for receipt in provenance.get("receipts", []):
        if receipt.get("sha256") != hash_bytes(files[receipt["path"]]):
            raise ToolError("FAILED", f"receipt evidence hash mismatch: {receipt['path']}")
        parsed = json.loads(files[receipt["path"]])
        require_schema(parsed, "loom.run-receipt")
        if parsed.get("state") not in COMPLETE_RECEIPT_STATES:
            raise ToolError("BLOCKED", f"incomplete package receipt: {receipt['path']}")
    evidence_paths = set()
    for evidence in provenance.get("evidence", []):
        package_path = relpath(evidence.get("path", ""))
        repository_path = relpath(evidence.get("repository_path", ""))
        if package_path != f"evidence/{repository_path}" or package_path in evidence_paths:
            raise ToolError("FAILED", f"invalid or duplicate evidence path: {package_path}")
        evidence_paths.add(package_path)
        if not re.fullmatch(r"[a-z0-9][a-z0-9._-]*", evidence.get("role", "")):
            raise ToolError("FAILED", f"invalid evidence role: {evidence.get('role')!r}")
        if evidence.get("mode") not in {"100644", "100755"}:
            raise ToolError("FAILED", f"invalid evidence mode: {repository_path}")
        if evidence.get("sha256") != hash_bytes(files[package_path]):
            raise ToolError("FAILED", f"evidence hash mismatch: {repository_path}")
    for row in provenance["changes"]:
        change_paths = [candidate for candidate in (row.get("old_path"), row.get("path")) if candidate]
        if not all(matches(candidate, allowlist) for candidate in change_paths):
            raise ToolError("FAILED", f"change outside task path allowlist: {change_paths}")
        for role, item in (("pre", row.get("old_path")), ("post", row.get("path"))):
            digest = row.get(f"{role}_sha256")
            if item and digest and hash_bytes(files[f"{role}images/{item}"]) != digest:
                raise ToolError("FAILED", f"declared {role}image mismatch: {item}")
    computed_subject = review_subject_identity(
        provenance["changes"], [*provenance.get("receipts", []), *provenance.get("evidence", [])])
    if provenance.get("review_subject_identity") != computed_subject:
        raise ToolError("FAILED", "review subject identity mismatch")
    mode = "package-only"
    if repo is not None:
        repo = repo_root(repo); base = expected_base
        current_repository = repository_identity(repo)
        captured_repository = provenance["repository_identity"]
        for key in ("resolved_toplevel", "resolved_git_dir", "resolved_git_common_dir", "current_index_path"):
            if current_repository[key] != captured_repository[key]:
                raise ToolError("FAILED", f"WRONG_WORKTREE: package captured for another repository ({key})")
        if git(repo, ["rev-parse", f"{base}^{{commit}}"]).decode().strip() != base:
            raise ToolError("FAILED", "local base commit mismatch")
        for row in provenance["changes"]:
            if (old := row.get("old_path")) and row.get("pre_sha256"):
                _, oid, data = base_blob(repo, base, old)
                if oid != row.get("pre_oid") or data is None or hash_bytes(data) != row["pre_sha256"]:
                    raise ToolError("FAILED", f"local base blob mismatch: {old}")
        for evidence in provenance.get("evidence", []):
            mode, _, data = base_blob(repo, base, evidence["repository_path"])
            if (data is None or hash_bytes(data) != evidence["sha256"] or
                    mode != evidence["mode"]):
                raise ToolError("FAILED", f"local base evidence mismatch: {evidence['repository_path']}")
        mode = "local-base-verified"
        for receipt in provenance.get("receipts", []):
            parsed = json.loads(files[receipt["path"]])
            if parsed.get("state") == "PASSED":
                current = snapshot(repo, load_policy(), parsed.get("argv", []), parsed.get("environment", {}))
                if current["execution_input_identity"] != parsed.get("input_after"):
                    raise ToolError("STALE", f"stale execution receipt: {receipt['path']}")
    with tempfile.TemporaryDirectory(prefix="loom-package-check-") as temp:
        root = Path(temp) / "repo"; root.mkdir(); run(["git", "init", "--quiet"], root)
        git(root, ["config", "core.autocrlf", "false"])
        git(root, ["config", "user.email", "tooling@example.invalid"])
        git(root, ["config", "user.name", "Loom Tooling Fixture"])
        write_preimages(root, provenance, files); git(root, ["add", "-A"]); restore_index_modes(root, provenance)
        git(root, ["commit", "--quiet", "--allow-empty", "-m", "preimage"])
        patch = Path(temp) / "complete.patch"; patch.write_bytes(files["PATCH.diff"])
        run(["git", "apply", "--binary", "--check", "--index", "--whitespace=nowarn", str(patch)], root)
        run(["git", "apply", "--binary", "--index", "--whitespace=nowarn", str(patch)], root)
        compare_images(root, provenance, True)
        actual_modes = {row["path"]: row["mode"] for row in tracked(root)}
        for row in provenance["changes"]:
            if (new := row.get("path")) and actual_modes.get(new) != row.get("post_mode"):
                raise ToolError("FAILED", f"postimage mode mismatch: {new}")
        expected_pairs = []
        for row in provenance["changes"]:
            expected_pairs.append((row["status"], row.get("old_path"), row.get("path")))
        expected_pairs.sort()
        actual_pairs = sorted((r["status"], r.get("old_path"), r.get("path")) for r in change_records(root, "HEAD"))
        if actual_pairs != expected_pairs:
            raise ToolError("FAILED", f"patch path inventory mismatch: {actual_pairs} != {expected_pairs}")
        run(["git", "apply", "--binary", "--check", "--reverse", "--index", "--whitespace=nowarn", str(patch)], root)
        run(["git", "apply", "--binary", "--reverse", "--index", "--whitespace=nowarn", str(patch)], root)
        compare_images(root, provenance, False)
        if git(root, ["status", "--porcelain=v1"]).strip():
            raise ToolError("FAILED", "reverse application did not recover all preimages")
    states = [row.get("state", "NOT_RUN") for row in provenance.get("receipts", [])] or ["NOT_RUN"]
    result = {"schema_version": SCHEMA_VERSION, "record_type": "loom.review-package-check-result",
            "toolkit_version": VERSION, "toolkit_source_identity": toolkit_source_identity(),
            "policy_version": provenance["policy_version"], "policy_sha256": provenance["policy_sha256"],
            "creation_timestamp": now(), "host_runtime_identity": host_runtime_identity(),
            "repository_identity": repository_identity(repo) if repo is not None else provenance["repository_identity"],
            "evidence_content_hash_algorithm": "sha256",
            "state": "PASSED", "claim": "package verified for review", "archive": str(path),
            "archive_sha256": hash_file(path), "files": len(files), "changes": len(provenance["changes"]),
            "evidence": len(provenance.get("evidence", [])),
            "expected_base": expected_base, "review_subject_identity": computed_subject,
            "preimage_verification": mode, "receipt_states": states,
            "does_not_imply": ["independent approval", "freeze authorization", "remote currency"]}
    return result


def doctor(repo: Path, policy: dict[str, Any]) -> dict[str, Any]:
    def version(argv: list[str]) -> str | None:
        try:
            result = run(argv, repo, check=False, timeout=10)
        except (OSError, subprocess.TimeoutExpired):
            return None
        text = (result.stdout + result.stderr).decode("utf-8", "replace").strip()
        return text.splitlines()[0] if result.returncode == 0 and text else None
    configs = [relative for relative in ("AGENTS.md", "AGENTS.override.md", ".cargo/config.toml",
                                          ".codex/config.toml", ".serena/project.yml")
               if (repo / relative).exists()]
    snap = snapshot(repo, policy)
    serena_version = version(["serena", "--version"])
    rust_analyzer_version = version(["rust-analyzer", "--version"])
    return {**evidence_envelope(repo, policy, "loom.doctor"),
            "state": "PASSED", "repo": str(repo), "head": snap["head"], "branch": snap["branch"],
            "object_format": snap["object_format"], "index_sha256": snap["index_sha256"],
            "dirty": snap["status"], "protected_src_lib_sha256": hash_file(repo / "src/lib.rs"),
            "config_locations": configs, "versions": {
                "python": sys.version.splitlines()[0], "git": version(["git", "--version"]),
                "cargo": version(["cargo", "+stable-x86_64-pc-windows-msvc", "-V"]),
                "rustc": version(["rustc", "+stable-x86_64-pc-windows-msvc", "-Vv"]),
                "codex": version(["codex", "--version"]), "serena": serena_version,
                "rust_analyzer": rust_analyzer_version},
            "host": "native-windows" if os.name == "nt" else os.name,
            "optional": {"serena": "AVAILABLE" if serena_version else "BLOCKED_NOT_INSTALLED",
                         "rust_analyzer": "AVAILABLE" if rust_analyzer_version else "BLOCKED_SHIM_OR_COMPONENT_MISSING"}}


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(prog="loom_dev.py")
    parser.add_argument("--repo", type=Path); parser.add_argument("--policy", type=Path, default=POLICY_PATH)
    parser.add_argument("--json", type=Path); commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("doctor")
    context_cmd = commands.add_parser("context"); context_cmd.add_argument("--lane"); context_cmd.add_argument("--topic")
    context_sub = context_cmd.add_subparsers(dest="context_command")
    snap = context_sub.add_parser("snapshot")
    snap.add_argument("--scope", action="append", required=True)
    delta = context_sub.add_parser("delta")
    delta.add_argument("--baseline", required=True)
    delta.add_argument("--offset", type=int, default=0); delta.add_argument("--limit", type=int, default=20)
    show = context_sub.add_parser("show")
    show.add_argument("--snapshot"); show.add_argument("--delta"); show.add_argument("--path", required=True)
    show.add_argument("--start", type=int); show.add_argument("--end", type=int); show.add_argument("--hunk")
    show.add_argument("--task", required=True)
    receipt = context_sub.add_parser("receipt")
    receipt.add_argument("receipt_id")
    for cache_command in (snap, delta, show, receipt):
        cache_command.add_argument("--cache-dir", type=Path, required=True)
    verify = commands.add_parser("verify"); verify_sub = verify.add_subparsers(dest="verify_command", required=True)
    plan = verify_sub.add_parser("plan"); plan.add_argument("--lane", required=True); plan.add_argument("--profile", choices=("edit", "review", "freeze-check"), required=True)
    plan.add_argument("--review-decision", type=Path); plan.add_argument("--review-package", type=Path)
    plan.add_argument("--expected-task-path", action="append", default=[]); plan.add_argument("--expected-base")
    execute = verify_sub.add_parser("run"); execute.add_argument("--lane", required=True); execute.add_argument("--profile", choices=("edit", "review", "freeze-check"), required=True); execute.add_argument("--artifact-dir", type=Path, required=True); execute.add_argument("--timeout-seconds", type=float); execute.add_argument("--review-decision", type=Path); execute.add_argument("--review-package", type=Path); execute.add_argument("--expected-task-path", action="append", default=[]); execute.add_argument("--expected-base")
    dep = commands.add_parser("dependency"); dep.add_argument("name"); dep.add_argument("--version"); dep.add_argument("--source"); dep.add_argument("--feature", action="append", default=[]); dep.add_argument("--target"); dep.add_argument("--file"); dep.add_argument("--symbol")
    inspect_cmd = commands.add_parser("inspection"); inspect_sub = inspect_cmd.add_subparsers(dest="inspection_command", required=True); inventory = inspect_sub.add_parser("inventory"); inventory.add_argument("--scope", action="append", required=True)
    package = commands.add_parser("package"); package_sub = package.add_subparsers(dest="package_command", required=True)
    package_build_cmd = package_sub.add_parser("build"); package_build_cmd.add_argument("--base", required=True); package_build_cmd.add_argument("--output", type=Path, required=True); package_build_cmd.add_argument("--task-path", action="append", required=True); package_build_cmd.add_argument("--exclude", action="append", default=[]); package_build_cmd.add_argument("--receipt", action="append", type=Path, default=[]); package_build_cmd.add_argument("--evidence", action="append", default=[], metavar="[ROLE=]REPO_PATH")
    package_verify_cmd = package_sub.add_parser("verify"); package_verify_cmd.add_argument("archive", type=Path); package_verify_cmd.add_argument("--without-local-base", action="store_true"); package_verify_cmd.add_argument("--expected-task-path", action="append", required=True); package_verify_cmd.add_argument("--expected-base", required=True)
    preservation = commands.add_parser("preservation"); preservation_sub = preservation.add_subparsers(dest="preservation_command", required=True)
    capture = preservation_sub.add_parser("capture"); capture.add_argument("--protected", action="append", default=[])
    check_preservation = preservation_sub.add_parser("check"); check_preservation.add_argument("baseline", type=Path); check_preservation.add_argument("--authorized-path", action="append", default=[])
    commands.add_parser("self-test")
    return parser


def emit(result: dict[str, Any], path: Path | None) -> None:
    if path:
        write_json(path, result)
    print(f"{result.get('state', 'UNPARSED')}: {result.get('claim') or result.get('lane') or result.get('repo') or ''}".rstrip())
    print(json.dumps(result, ensure_ascii=False, indent=2))


def main(argv: Sequence[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    repo = None; policy = None
    try:
        repo_optional = args.command == "package" and args.package_command == "verify" and args.without_local_base
        if args.repo is None and not repo_optional:
            raise ToolError("BLOCKED", "--repo is required for this command")
        repo = (repo_root(args.repo, enforce_invocation_worktree=True)
                if args.repo is not None else None)
        policy = load_policy(args.policy)
        if args.command == "doctor":
            result = doctor(repo, policy)
        elif args.command == "context":
            if args.context_command:
                module_path = Path(__file__).with_name("context_cache.py")
                spec = importlib.util.spec_from_file_location("loom_context_cache", module_path)
                module = importlib.util.module_from_spec(spec)
                spec.loader.exec_module(module)
                result = module.dispatch(SimpleNamespace(**globals()), args)
            elif args.lane:
                result = context(repo, policy, args.lane, args.topic)
            else:
                raise ToolError("BLOCKED", "context needs --lane or a cache subcommand")
        elif args.command == "verify" and args.verify_command == "plan":
            result = verify_plan(repo, policy, args.lane, args.profile, args.review_decision,
                                 args.review_package, args.expected_task_path, args.expected_base)
        elif args.command == "verify" and args.verify_command == "run":
            result = verify_run(repo, policy, args.lane, args.profile, args.artifact_dir,
                                args.timeout_seconds, args.review_decision, args.review_package,
                                args.expected_task_path, args.expected_base)
        elif args.command == "dependency":
            result = dependency(repo, args.name, args.version, args.source, args.feature, args.target, args.file, args.symbol)
        elif args.command == "inspection":
            result = inspection(repo, args.scope, policy)
        elif args.command == "package" and args.package_command == "build":
            result = package_build(repo, args.base, args.output, args.task_path,
                                   args.exclude, args.receipt, args.evidence)
        elif args.command == "package" and args.package_command == "verify":
            result = package_verify(args.archive, None if args.without_local_base else repo,
                                    args.expected_task_path, args.expected_base)
        elif args.command == "self-test":
            test = Path(__file__).with_name("tests") / "test_loom_dev.py"
            process = run([sys.executable, "-B", "-m", "unittest", "-v", str(test)], repo, check=False)
            sys.stdout.buffer.write(process.stdout); sys.stderr.buffer.write(process.stderr)
            result = {**evidence_envelope(repo, policy, "loom.self-test-result"),
                      "state": "PASSED" if process.returncode == 0 else "FAILED", "exit_code": process.returncode}
        elif args.command == "preservation" and args.preservation_command == "capture":
            result = preservation_capture(repo, policy, args.protected)
        elif args.command == "preservation" and args.preservation_command == "check":
            result = preservation_check(repo, policy, args.baseline, args.authorized_path)
        else:
            raise ToolError("BLOCKED", "unsupported command")
        emit(result, args.json)
        return 0 if result.get("state") == "PASSED" else 2
    except ToolError as exc:
        result = ({**evidence_envelope(repo, policy, "loom.tool-error"),
                   "state": exc.state, "error": str(exc)} if repo is not None and policy is not None
                  else {"schema_version": SCHEMA_VERSION, "record_type": "loom.tool-error",
                        "toolkit_version": VERSION, "toolkit_source_identity": toolkit_source_identity(),
                        "creation_timestamp": now(), "evidence_content_hash_algorithm": "sha256",
                        "state": exc.state, "error": str(exc)})
        emit(result, args.json)
        return 2


if __name__ == "__main__":
    raise SystemExit(main())
