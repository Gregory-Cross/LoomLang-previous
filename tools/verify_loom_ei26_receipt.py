"""Fail-closed reusable verifier for the bounded EI26 checkpoint receipt.

This verifies one selected EI26 subject.  It does not rerun Rust or grant
production installation, capacity acceptance, or independent approval.
"""
from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
from pathlib import Path
import re
import subprocess
import sys
from typing import Any, Callable


class ReceiptFailure(ValueError):
    def __init__(self, code: str, detail: str):
        self.code = code
        super().__init__(detail)


def require(condition: bool, code: str, detail: str) -> None:
    if not condition:
        raise ReceiptFailure(code, detail)


def sha(raw: bytes) -> str:
    return hashlib.sha256(raw).hexdigest()


def strict_object(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    result: dict[str, Any] = {}
    for key, value in pairs:
        require(key not in result, "DUPLICATE_JSON_KEY", key)
        result[key] = value
    return result


def load_bytes(raw: bytes, label: str) -> Any:
    try:
        return json.loads(raw, object_pairs_hook=strict_object)
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise ReceiptFailure("INVALID_JSON", f"{label}: {error}") from error


def resolve_beneath(root: Path, relative: str, code: str) -> Path:
    require(type(relative) is str and bool(relative), code, "empty or non-string path")
    candidate = Path(relative)
    require(not candidate.is_absolute(), code, relative)
    resolved = (root / candidate).resolve()
    require(resolved.is_relative_to(root.resolve()), code, relative)
    return resolved


def pinned_json(root: Path, entry: dict[str, Any], label: str) -> Any:
    require(type(entry) is dict and set(entry) == {"path", "sha256"}, "SUBJECT_SCHEMA", label)
    expected = entry["sha256"]
    require(type(expected) is str and re.fullmatch(r"[0-9a-f]{64}", expected) is not None,
            "SUBJECT_SCHEMA", f"{label} digest")
    path = resolve_beneath(root, entry["path"], "INPUT_ESCAPE")
    require(path.is_file(), "MISSING_INPUT", str(path))
    raw = path.read_bytes()
    require(sha(raw) == expected, "INPUT_MISMATCH", label)
    return load_bytes(raw, label)


def validate_snapshot_schema(value: Any, label: str) -> dict[str, Any]:
    require(type(value) is dict and set(value) == {"files", "source_sha256", "head", "index_sha256"},
            "SNAPSHOT_SCHEMA", label)
    require(type(value["files"]) is dict, "SNAPSHOT_SCHEMA", f"{label} files")
    for field in ("source_sha256", "index_sha256"):
        require(type(value[field]) is str and re.fullmatch(r"[0-9a-f]{64}", value[field]) is not None,
                "SNAPSHOT_SCHEMA", f"{label} {field}")
    require(type(value["head"]) is str and re.fullmatch(r"[0-9a-f]{40}", value["head"]) is not None,
            "SNAPSHOT_SCHEMA", f"{label} head")
    for path, digest in value["files"].items():
        require(type(path) is str and bool(path), "SNAPSHOT_SCHEMA", f"{label} file path")
        parsed = Path(path)
        require(not parsed.is_absolute() and ".." not in parsed.parts,
                "SNAPSHOT_SCHEMA", f"{label} unsafe file path {path}")
        require(digest is None or
                (type(digest) is str and re.fullmatch(r"[0-9a-f]{64}", digest) is not None),
                "SNAPSHOT_SCHEMA", f"{label} file digest {path}")
    canonical_files = json.dumps(value["files"], sort_keys=True, separators=(",", ":")).encode()
    require(sha(canonical_files) == value["source_sha256"], "SNAPSHOT_DIGEST", label)
    return value


def validate_delta(before: dict[str, Any], final: dict[str, Any], delta: Any) -> list[str]:
    validate_snapshot_schema(before, "before")
    validate_snapshot_schema(final, "final")
    require(before["head"] == final["head"], "HEAD_CHANGED", "EI26 delta changed HEAD")
    require(before["index_sha256"] == final["index_sha256"], "INDEX_CHANGED", "EI26 delta changed index")
    require(type(delta) is list and bool(delta), "DELTA_SCHEMA", "nonempty list required")
    rows: dict[str, dict[str, Any]] = {}
    for row in delta:
        require(type(row) is dict and set(row) == {"path", "before_sha256", "after_sha256"},
                "DELTA_SCHEMA", repr(row))
        path = row["path"]
        require(type(path) is str and bool(path) and path not in rows, "DELTA_SCHEMA", str(path))
        for field in ("before_sha256", "after_sha256"):
            digest = row[field]
            require(digest is None or
                    (type(digest) is str and re.fullmatch(r"[0-9a-f]{64}", digest) is not None),
                    "DELTA_SCHEMA", f"{path} {field}")
        require(row["before_sha256"] != row["after_sha256"], "UNCHANGED_DELTA_ROW", path)
        rows[path] = row
    missing = object()
    all_paths = set(before["files"]) | set(final["files"])
    changed = {path for path in all_paths
               if before["files"].get(path, missing) != final["files"].get(path, missing)}
    require(changed == set(rows), "PRESERVATION_MISMATCH",
            f"recorded={sorted(rows)} actual={sorted(changed)}")
    for path, row in rows.items():
        if row["before_sha256"] is None:
            require(path not in before["files"], "DELTA_BEFORE_MISMATCH", path)
        else:
            require(before["files"].get(path, missing) == row["before_sha256"],
                    "DELTA_BEFORE_MISMATCH", path)
        if row["after_sha256"] is None:
            require(path not in final["files"], "DELTA_AFTER_MISMATCH", path)
        else:
            require(final["files"].get(path, missing) == row["after_sha256"],
                    "DELTA_AFTER_MISMATCH", path)
    return sorted(rows)


def validate_before_copies(evidence: Path, delta: Any) -> None:
    for row in delta:
        path = resolve_beneath(evidence / "before", row["path"], "BEFORE_ESCAPE")
        digest = row["before_sha256"]
        if digest is None:
            require(not path.exists(), "UNEXPECTED_BEFORE_COPY", row["path"])
        else:
            require(path.is_file(), "MISSING_BEFORE_COPY", row["path"])
            require(sha(path.read_bytes()) == digest, "BEFORE_COPY_MISMATCH", row["path"])


def validate_after_files(repo: Path, delta: Any) -> None:
    for row in delta:
        path = resolve_beneath(repo, row["path"], "SOURCE_ESCAPE")
        require(path.is_file(), "MISSING_AFTER_FILE", row["path"])
        require(sha(path.read_bytes()) == row["after_sha256"], "AFTER_FILE_MISMATCH", row["path"])


def validate_module_closure_text(before_private: str, after_private: str,
                                 before_fixture: str, after_fixture: str) -> dict[str, bool]:
    for name in ("frozen_inputs_derived", "frozen_inputs_validated", "prospective_derived"):
        block = ("                    #[cfg(test)]\n"
                 "                    if let Some(options) = reservation.as_ref() {\n"
                 f"                        options.trace.borrow_mut().{name} = true;\n"
                 "                    }\n")
        require(after_private.count(block) == 1, "MILESTONE_SOURCE_MISMATCH", name)
        after_private = after_private.replace(block, "", 1)
    require(after_private == before_private, "PRIVATE_SOURCE_DELTA", "changes beyond three cfg(test) flags")
    restored_fixture = after_fixture.replace(
        "pub(super) fn static_reference_origin_fixture()",
        "fn static_reference_origin_fixture()", 1)
    require(restored_fixture == before_fixture, "FIXTURE_SOURCE_DELTA", "visibility-only change required")
    marker = "#[cfg(test)]\nmod tests"
    require(marker in after_fixture, "TEST_MODULE_MISSING", "fixture module")
    require(after_fixture.index("fn static_reference_origin_fixture()") > after_fixture.index(marker),
            "FIXTURE_VISIBILITY_SCOPE", "fixture module")
    module_route = '#[cfg(test)]\n#[path = "i2p_dimension_acquisition.rs"]\nmod dimension_acquisition;'
    require(module_route in after_private, "MODULE_ROUTE", "complete modules are not test-only")
    return {"P_only_three_cfg_test_flags": True,
            "I1_only_private_fixture_visibility": True,
            "complete_modules_reachable_only_below_test_acquisition": True}


def validate_module_closure(repo: Path, evidence: Path, closure: dict[str, Any]) -> dict[str, bool]:
    require(type(closure) is dict and set(closure) == {"private_candidate", "fixture_module", "prefix"},
            "SUBJECT_SCHEMA", "module_closure")
    private_relative = closure["private_candidate"]
    fixture_relative = closure["fixture_module"]
    require(private_relative == closure["prefix"] + "i2p_private_candidate.rs",
            "SUBJECT_SCHEMA", "private candidate prefix")
    return validate_module_closure_text(
        resolve_beneath(evidence / "before", private_relative, "BEFORE_ESCAPE").read_text("utf-8"),
        resolve_beneath(repo, private_relative, "SOURCE_ESCAPE").read_text("utf-8"),
        resolve_beneath(evidence / "before", fixture_relative, "BEFORE_ESCAPE").read_text("utf-8"),
        resolve_beneath(repo, fixture_relative, "SOURCE_ESCAPE").read_text("utf-8"),
    )


def validate_run_receipt(evidence: Path, receipt: Any) -> tuple[bytes, dict[str, Any]]:
    require(type(receipt) is dict, "RUN_SCHEMA", "complete run")
    require(receipt.get("exit_code") == 0, "RUN_EXIT", str(receipt.get("exit_code")))
    for label in ("source", "stdout", "stderr"):
        entry = receipt.get(label)
        require(type(entry) is dict and set(entry) == {"path", "sha256"}, "RUN_SCHEMA", label)
        path = Path(entry["path"]).resolve()
        require(path.is_relative_to(evidence.resolve()), "RUN_INPUT_ESCAPE", str(path))
        require(path.is_file(), "RUN_INPUT_MISSING", str(path))
        require(type(entry["sha256"]) is str and re.fullmatch(r"[0-9a-f]{64}", entry["sha256"]) is not None,
                "RUN_SCHEMA", f"{label} digest")
        require(sha(path.read_bytes()) == entry["sha256"], "RUN_INPUT_MISMATCH", label)
    source_path = Path(receipt["source"]["path"])
    run_source = validate_snapshot_schema(
        load_bytes(source_path.read_bytes(), "complete run source"), "complete run source"
    )
    return Path(receipt["stdout"]["path"]).read_bytes(), run_source


def validate_observations(raw: bytes, expected: Any) -> list[dict[str, Any]]:
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError as error:
        raise ReceiptFailure("OUTPUT_ENCODING", str(error)) from error
    require(type(expected) is list and bool(expected), "SUBJECT_SCHEMA", "observations")
    results = []
    for row in expected:
        require(type(row) is dict and set(row) == {"name", "value", "outcome"},
                "SUBJECT_SCHEMA", "observation")
        name, value, outcome = row["name"], row["value"], row["outcome"]
        require(type(name) is str and type(value) is int and type(outcome) is str,
                "SUBJECT_SCHEMA", "observation types")
        lines = [line for line in text.splitlines() if f"EI25_CORPUS name={name} " in line]
        require(len(lines) == 1, "OBSERVATION_CARDINALITY", name)
        line = lines[0]
        require(f"outcome={outcome} trace=" in line, "OBSERVATION_OUTCOME", name)
        markers = [f"computed: Some({value})", f"authorizer_operand: Some({value})",
                   "checked: true", "protected_entered: true", "frozen_inputs_derived: true",
                   "frozen_inputs_validated: true", "prospective_derived: true"]
        for marker in markers:
            require(marker in line, "OBSERVATION_MARKER", f"{name}: {marker}")
        results.append({"name": name, "value": value, "outcome": outcome,
                        "all_three_actual_boundary_flags": True})
    return results


def validate_links(repo: Path, documents: Any) -> int:
    require(type(documents) is list and bool(documents), "SUBJECT_SCHEMA", "documents")
    count = 0
    for relative in documents:
        path = resolve_beneath(repo, relative, "DOCUMENT_ESCAPE")
        require(path.is_file(), "DOCUMENT_MISSING", relative)
        text = path.read_text("utf-8")
        for destination in re.findall(r"\]\(([^)]+)\)", text):
            if "://" in destination or destination.startswith("#"):
                continue
            target_text = destination.split("#", 1)[0]
            require(bool(target_text), "LINK_EMPTY", f"{relative}: {destination}")
            target = (path.parent / target_text).resolve()
            require(target.is_relative_to(repo.resolve()), "LINK_ESCAPE", destination)
            require(target.exists(), "LINK_MISSING", f"{relative}: {destination}")
            count += 1
    return count


def validate_whitespace(repo: Path, changed_paths: list[str],
                        runner: Callable[..., subprocess.CompletedProcess[bytes]] = subprocess.run
                        ) -> dict[str, Any]:
    argv = ["git", "diff", "--check", "--", *changed_paths]
    result = runner(argv, cwd=repo, capture_output=True)
    require(result.returncode == 0, "WHITESPACE_FAILED",
            f"exit={result.returncode} stdout={result.stdout!r} stderr={result.stderr!r}")
    require(result.stdout == b"" and result.stderr == b"", "WHITESPACE_OUTPUT",
            f"stdout={result.stdout!r} stderr={result.stderr!r}")
    return {"argv": argv, "exit_code": result.returncode}


def load_source_helper(repo: Path, expected_sha256: str):
    path = repo / "tools" / "verify_loom_r1_compatibility.py"
    require(path.is_file(), "SOURCE_HELPER_MISSING", str(path))
    require(sha(path.read_bytes()) == expected_sha256, "SOURCE_HELPER_MISMATCH", str(path))
    spec = importlib.util.spec_from_file_location("loom_ei26_source_helper", path)
    require(spec is not None and spec.loader is not None, "SOURCE_HELPER_LOAD", str(path))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def execute(repo: Path, evidence: Path, subject_path: Path, expected_subject_sha256: str,
            runner: Callable[..., subprocess.CompletedProcess[bytes]] = subprocess.run) -> dict[str, Any]:
    repo = repo.resolve(strict=True)
    evidence = evidence.resolve(strict=True)
    subject_raw = subject_path.read_bytes()
    require(re.fullmatch(r"[0-9a-f]{64}", expected_subject_sha256) is not None,
            "SUBJECT_SCHEMA", "expected subject digest")
    require(sha(subject_raw) == expected_subject_sha256, "SUBJECT_MISMATCH", str(subject_path))
    subject = load_bytes(subject_raw, "receipt subject")
    require(type(subject) is dict and set(subject) == {
        "schema", "repository", "inputs", "module_closure", "documents", "observations",
        "run_to_final_documentary_delta"
    }, "SUBJECT_SCHEMA", "top-level fields")
    require(subject["schema"] == "loom.ei26.receipt-subject.v1", "SUBJECT_SCHEMA", "schema")
    require(Path(subject.get("repository", "")).resolve() == repo, "REPOSITORY_MISMATCH", str(repo))
    inputs = subject.get("inputs")
    require(type(inputs) is dict and set(inputs) == {
        "historical_helper", "before_source", "final_source", "delta", "complete_run",
        "source_helper_sha256"
    }, "SUBJECT_SCHEMA", "inputs")
    source_helper_sha = inputs.get("source_helper_sha256")
    require(type(source_helper_sha) is str and re.fullmatch(r"[0-9a-f]{64}", source_helper_sha) is not None,
            "SUBJECT_SCHEMA", "source helper digest")
    source_helper = load_source_helper(repo, source_helper_sha)
    historical = inputs.get("historical_helper")
    require(type(historical) is dict, "SUBJECT_SCHEMA", "historical helper")
    historical_path = resolve_beneath(evidence, historical.get("path", ""), "INPUT_ESCAPE")
    require(historical_path.is_file() and sha(historical_path.read_bytes()) == historical.get("sha256"),
            "HISTORICAL_HELPER_MISMATCH", str(historical_path))

    before = validate_snapshot_schema(pinned_json(evidence, inputs["before_source"], "before source"), "before")
    final = validate_snapshot_schema(pinned_json(evidence, inputs["final_source"], "final source"), "final")
    delta = pinned_json(evidence, inputs["delta"], "delta")
    changed_paths = validate_delta(before, final, delta)
    validate_before_copies(evidence, delta)
    validate_after_files(repo, delta)
    source_helper.same_source(source_helper.snapshot(repo), final)
    closure = validate_module_closure(repo, evidence, subject.get("module_closure"))
    complete_receipt = pinned_json(evidence, inputs["complete_run"], "complete run")
    output, run_source = validate_run_receipt(evidence, complete_receipt)
    run_to_final = validate_delta(
        run_source, final, subject.get("run_to_final_documentary_delta")
    )
    require(run_to_final == sorted(subject.get("documents", [])),
            "RUN_SOURCE_SCOPE", f"non-documentary run-to-final delta: {run_to_final}")
    observations = validate_observations(output, subject.get("observations"))
    whitespace = validate_whitespace(repo, changed_paths, runner)
    links = validate_links(repo, subject.get("documents"))
    source_helper.same_source(source_helper.snapshot(repo), final)
    return {"schema": "loom.ei26.receipt-verification.v1", "status": "PASS",
            "subject_sha256": expected_subject_sha256, "source_sha256": final["source_sha256"],
            "tested_source_sha256": run_source["source_sha256"],
            "historical_helper_preserved": True, "changed_paths": changed_paths,
            "preservation_checked": True, "module_closure": closure,
            "scoped_whitespace": whitespace, "links_checked": links,
            "actual_boundary_observations": observations,
            "scope": "Recorded EI26 source/delta/closure/output checks only; no Rust rerun or approval."}


def validate_output_target(output: Path, repo: Path, evidence: Path) -> Path:
    output = output.resolve()
    require(not output.exists(), "OUTPUT_EXISTS", str(output))
    require(output.parent.is_dir(), "OUTPUT_PARENT", str(output.parent))
    require(not output.is_relative_to(repo.resolve()), "OUTPUT_SCOPE", "output inside repository")
    require(not output.is_relative_to(evidence.resolve()), "OUTPUT_SCOPE",
            "output inside historical evidence")
    return output


def write_new_json(output: Path, value: dict[str, Any]) -> None:
    with output.open("x", encoding="utf-8", newline="\n") as stream:
        stream.write(json.dumps(value, indent=2) + "\n")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, required=True)
    parser.add_argument("--evidence", type=Path, required=True)
    parser.add_argument("--subject", type=Path, required=True)
    parser.add_argument("--expected-subject-sha256", required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args(argv)
    output: Path | None = None
    output_is_valid = False
    try:
        output = validate_output_target(args.output, args.repo, args.evidence)
        output_is_valid = True
        result = execute(args.repo, args.evidence, args.subject, args.expected_subject_sha256)
        write_new_json(output, result)
        print(json.dumps({"status": result["status"], "source_sha256": result["source_sha256"]}))
        return 0
    except (ReceiptFailure, OSError, KeyError, TypeError, ValueError) as error:
        failure = {"schema": "loom.ei26.receipt-verification.v1", "status": "FAIL",
                   "code": getattr(error, "code", "EXECUTION_ERROR"), "detail": str(error)}
        if output_is_valid and output is not None:
            try:
                write_new_json(output, failure)
            except FileExistsError:
                pass
            except OSError as write_error:
                failure["receipt_write_error"] = str(write_error)
        print(json.dumps(failure))
        return 1


if __name__ == "__main__":
    sys.exit(main())
