from __future__ import annotations

import importlib.util
import json
import os
import stat
import subprocess
import sys
import tempfile
import threading
import unittest
from unittest import mock
import zipfile
from pathlib import Path

MODULE_PATH = Path(__file__).parents[1] / "loom_dev.py"
SPEC = importlib.util.spec_from_file_location("loom_dev", MODULE_PATH)
loom = importlib.util.module_from_spec(SPEC)
assert SPEC.loader
SPEC.loader.exec_module(loom)


class Fixture:
    def __init__(self, root: Path):
        self.root = root
        self.root.mkdir(parents=True, exist_ok=True)
        loom.run(["git", "init", "--quiet"], root)
        loom.git(root, ["config", "core.autocrlf", "false"])
        loom.git(root, ["config", "user.email", "fixture@example.invalid"])
        loom.git(root, ["config", "user.name", "Tool Fixture"])

    def write(self, path: str, data: bytes) -> None:
        target = self.root / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)

    def commit(self) -> str:
        loom.git(self.root, ["add", "-A"])
        loom.git(self.root, ["commit", "--quiet", "-m", "base"])
        return loom.git(self.root, ["rev-parse", "HEAD"]).decode().strip()


def policy() -> dict:
    return {"schema_version": loom.SCHEMA_VERSION, "policy_version": "fixture-1",
            "execution_excludes": ["docs/audits/**"]}


def rewrite_zip(source: Path, output: Path, mutate) -> None:
    with zipfile.ZipFile(source) as archive:
        files = {info.filename: archive.read(info) for info in archive.infolist()}
    mutate(files)
    with zipfile.ZipFile(output, "w") as archive:
        for name in sorted(files):
            loom.zip_write(archive, name, files[name])


def refresh_manifest(files: dict[str, bytes]) -> None:
    files["MANIFEST.sha256"] = b"".join(
        f"{loom.hash_bytes(files[name])} *{name}\n".encode() for name in sorted(files) if name != "MANIFEST.sha256")


class GitEnvironmentTests(unittest.TestCase):
    def test_inherited_trust_is_preserved_without_broadening(self):
        original = {"GIT_CONFIG_COUNT": "2",
                    "GIT_CONFIG_KEY_0": "safe.directory", "GIT_CONFIG_VALUE_0": "C:/exact/repo",
                    "GIT_CONFIG_KEY_1": "safe.directory", "GIT_CONFIG_VALUE_1": "C:/exact/repo/*"}
        with mock.patch.dict(os.environ, original, clear=True):
            result = loom.safe_env()
            self.assertEqual(dict(os.environ), original)
        self.assertEqual(result["GIT_CONFIG_COUNT"], "4")
        for key, value in original.items():
            if key != "GIT_CONFIG_COUNT":
                self.assertEqual(result[key], value)
        self.assertEqual(result["GIT_CONFIG_KEY_2"], "core.hooksPath")
        self.assertEqual(result["GIT_CONFIG_VALUE_2"], os.devnull)
        self.assertEqual(result["GIT_CONFIG_KEY_3"], "diff.external")
        self.assertEqual(result["GIT_CONFIG_VALUE_3"], "")

    def test_guards_override_extra_without_mutating_it(self):
        extra = {"GIT_CONFIG_COUNT": "1", "GIT_CONFIG_KEY_0": "core.hooksPath",
                 "GIT_CONFIG_VALUE_0": "unsafe-hook", "GIT_EXTERNAL_DIFF": "unsafe-diff",
                 "GIT_TERMINAL_PROMPT": "1", "GIT_OPTIONAL_LOCKS": "1"}
        with mock.patch.dict(os.environ, {}, clear=True):
            result = loom.safe_env(extra)
        self.assertEqual(extra["GIT_TERMINAL_PROMPT"], "1")
        self.assertEqual(result["GIT_CONFIG_VALUE_1"], os.devnull)
        self.assertEqual(result["GIT_CONFIG_VALUE_2"], "")
        self.assertNotIn("GIT_EXTERNAL_DIFF", result)
        self.assertEqual(result["GIT_TERMINAL_PROMPT"], "0")
        self.assertEqual(result["GIT_OPTIONAL_LOCKS"], "0")

    def test_repeated_preparation_is_idempotent(self):
        with mock.patch.dict(os.environ, {}, clear=True):
            first = loom.safe_env()
            self.assertEqual(first, loom.safe_env(first))

    def test_missing_empty_and_zero_count_are_valid(self):
        for original in ({}, {"GIT_CONFIG_COUNT": ""}, {"GIT_CONFIG_COUNT": "0"}):
            with self.subTest(original=original), mock.patch.dict(os.environ, original, clear=True):
                self.assertEqual("2", loom.safe_env()["GIT_CONFIG_COUNT"])

    def test_malformed_counts_fail_closed(self):
        for count in ("-1", "+1", "x", "1.0", "9" * 5000, "999999"):
            with self.subTest(count=count[:20]), mock.patch.dict(
                    os.environ, {"GIT_CONFIG_COUNT": count}, clear=True):
                with self.assertRaisesRegex(loom.ToolError, "INVALID_GIT_ENVIRONMENT"):
                    loom.safe_env()

    def test_missing_and_invalid_pairs_fail_without_echoing_values(self):
        for pair in ({}, {"GIT_CONFIG_KEY_0": "safe.directory"},
                     {"GIT_CONFIG_VALUE_0": "secret"},
                     {"GIT_CONFIG_KEY_0": "", "GIT_CONFIG_VALUE_0": "secret"},
                     {"GIT_CONFIG_KEY_0": "safe.directory", "GIT_CONFIG_VALUE_0": "secret\x00bad"}):
            with self.subTest(pair=list(pair)), mock.patch.dict(os.environ, {}, clear=True):
                with self.assertRaises(loom.ToolError) as caught:
                    loom.safe_env({"GIT_CONFIG_COUNT": "1", **pair})
                self.assertNotIn("secret", str(caught.exception))

    def test_git_observes_preserved_settings_and_final_guards(self):
        with tempfile.TemporaryDirectory() as directory:
            extra = {"GIT_CONFIG_COUNT": "2",
                     "GIT_CONFIG_KEY_0": "safe.directory", "GIT_CONFIG_VALUE_0": "C:/exact/repo",
                     "GIT_CONFIG_KEY_1": "core.hooksPath", "GIT_CONFIG_VALUE_1": "unsafe-hook"}
            result = loom.run(["git", "config", "--get-all", "safe.directory"],
                              Path(directory), env=extra)
            self.assertIn(b"C:/exact/repo", result.stdout)
            result = loom.run(["git", "config", "--get", "core.hooksPath"],
                              Path(directory), env=extra)
            self.assertEqual(os.devnull, result.stdout.decode().strip())

    def test_repo_error_preserves_ownership_diagnostic(self):
        failed = subprocess.CompletedProcess([], 128, b"",
                                             b"fatal: detected dubious ownership in repository")
        with mock.patch.object(loom, "run", return_value=failed):
            with self.assertRaisesRegex(loom.ToolError,
                                        "GIT_REPOSITORY_DISCOVERY_FAILED.*dubious ownership"):
                loom.repo_root(Path.cwd())

    def test_nonrepository_remains_rejected_with_actual_diagnostic(self):
        with tempfile.TemporaryDirectory() as directory:
            with self.assertRaisesRegex(loom.ToolError,
                                        "GIT_REPOSITORY_DISCOVERY_FAILED.*not a git repository"):
                loom.repo_root(Path(directory))


class SnapshotAndSelectionTests(unittest.TestCase):
    def test_source_change_under_same_head_invalidates_receipt_identity(self):
        with tempfile.TemporaryDirectory() as directory:
            fixture = Fixture(Path(directory)); fixture.write("src/a.rs", b"one\n"); head = fixture.commit()
            first = loom.snapshot(fixture.root, policy(), ["test"], {})
            fixture.write("src/a.rs", b"two\n")
            second = loom.snapshot(fixture.root, policy(), ["test"], {})
            self.assertEqual(head, second["head"])
            self.assertNotEqual(first["execution_input_identity"], second["execution_input_identity"])

    def test_docs_only_unstaged_staged_and_committed_leave_execution_identity(self):
        with tempfile.TemporaryDirectory() as directory:
            fixture = Fixture(Path(directory)); fixture.write("src/a.rs", b"one\n"); fixture.write("docs/audits/x.md", b"old\n"); fixture.commit()
            first = loom.snapshot(fixture.root, policy())
            fixture.write("docs/audits/x.md", b"new\n")
            unstaged = loom.snapshot(fixture.root, policy())
            loom.git(fixture.root, ["add", "docs/audits/x.md"])
            staged = loom.snapshot(fixture.root, policy())
            loom.git(fixture.root, ["commit", "--quiet", "-m", "docs only"])
            committed = loom.snapshot(fixture.root, policy())
            identities = {row["execution_input_identity"] for row in (first, unstaged, staged, committed)}
            self.assertEqual(1, len(identities))
            self.assertEqual(4, len({row["repository_state_identity"] for row in
                                     (first, unstaged, staged, committed)}))

    def test_zero_and_missing_test_selection_are_detectable(self):
        self.assertEqual([], loom.parse_test_list(b"0 tests, 0 benchmarks\n"))
        names = loom.parse_test_list(b"module::d::same_helper: test\n")
        self.assertFalse(any("module::b::same_helper" in name for name in names))
        self.assertTrue(any("module::d::same_helper" in name for name in names))

    def test_output_parser_keeps_ignored_filtered_and_failure(self):
        parsed = loom.parse_test_results(b"test result: FAILED. 2 passed; 1 failed; 3 ignored; 0 measured; 9 filtered out\n")
        self.assertEqual({"passed": 2, "failed": 1, "ignored": 3, "measured": 0, "filtered": 9}, parsed["suites"][0])
        self.assertFalse(loom.parse_test_results(b"unrecognized success\n")["parsed"])

    def test_two_worktrees_same_head_reject_wrong_launch_context(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); fixture = Fixture(root / "a")
            fixture.write("src/a.rs", b"a\n"); fixture.commit()
            second = root / "b"
            loom.git(fixture.root, ["worktree", "add", "--detach", str(second), "HEAD"])
            original = Path.cwd()
            try:
                os.chdir(second)
                with self.assertRaisesRegex(loom.ToolError, "WRONG_WORKTREE"):
                    loom.repo_root(fixture.root, enforce_invocation_worktree=True)
            finally:
                os.chdir(original)

    def test_preexisting_dirty_source_survives_tooling_byte_exactly(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); fixture = Fixture(root / "repo")
            fixture.write("src/compiler.rs", b"base\n"); fixture.commit()
            fixture.write("src/compiler.rs", b"user dirty bytes\r\n")
            baseline = loom.preservation_capture(fixture.root, policy(), ["src/compiler.rs"])
            baseline_path = root / "baseline.json"; loom.write_json(baseline_path, baseline)
            loom.snapshot(fixture.root, policy())
            result = loom.preservation_check(fixture.root, policy(), baseline_path, ["tools/codex/**"])
            self.assertEqual("PASSED", result["state"])
            self.assertEqual(b"user dirty bytes\r\n", (fixture.root / "src/compiler.rs").read_bytes())

    def test_unknown_evidence_schema_fails_closed(self):
        with self.assertRaisesRegex(loom.ToolError, "UNSUPPORTED_SCHEMA_VERSION"):
            loom.require_schema({"schema_version": loom.SCHEMA_VERSION + 1,
                                 "record_type": "loom.run-receipt"},
                                "loom.run-receipt")


class InspectionTests(unittest.TestCase):
    def test_b_and_d_same_named_helpers_remain_path_distinct(self):
        with tempfile.TemporaryDirectory() as directory:
            fixture = Fixture(Path(directory))
            fixture.write("src/b.rs", b"fn direct_protocol_ref_observed() { let _ = x.clone(); }\n")
            fixture.write("src/d.rs", b"fn direct_protocol_ref_observed() { let _ = y.clone(); }\n")
            fixture.commit()
            result = loom.inspection(fixture.root, ["src"], policy())
            rows = [row for row in result["candidates"] if row["function"] == "direct_protocol_ref_observed"]
            self.assertEqual(["src/b.rs", "src/d.rs"], sorted(set(row["path"] for row in rows)))
            self.assertTrue(all(row["status"] == "SOURCE_EVIDENCE_REQUIRED" for row in rows))


class DependencyAndRunTests(unittest.TestCase):
    def test_freeze_check_without_independent_approval_is_blocked(self):
        with tempfile.TemporaryDirectory() as directory:
            fixture = Fixture(Path(directory) / "repo"); fixture.write("src/a", b"a"); fixture.commit()
            freeze_policy = {"schema_version": loom.SCHEMA_VERSION, "policy_version": "fixture-1", "execution_excludes": [],
                             "environment": {},
                             "lanes": {"x": {"profiles": {"freeze-check": ["ok"]},
                                               "freeze_prerequisites": ["exact_reviewed_commit", "clean_worktree",
                                                                        "current_receipts", "independent_review_decision"]}},
                             "commands": {"ok": {"argv": [sys.executable, "-c", "print('ok')"],
                                                  "kind": "command"}}}
            plan = loom.verify_plan(fixture.root, freeze_policy, "x", "freeze-check")
            result = loom.verify_run(fixture.root, freeze_policy, "x", "freeze-check",
                                     Path(directory) / "must-not-run")
            self.assertEqual("BLOCKED", plan["state"])
            self.assertEqual("NOT_RUN", plan["freeze_prerequisite_states"]["independent_review_decision"]["state"])
            self.assertEqual("BLOCKED", result["state"])
            self.assertFalse((Path(directory) / "must-not-run").exists())
            base = loom.git(fixture.root, ["rev-parse", "HEAD"]).decode().strip()
            fixture.write("src/a", b"approved")
            package = Path(directory) / "review.zip"
            built = loom.package_build(fixture.root, base, package, ["src/**"], [], [])
            decision = {"schema_version": loom.SCHEMA_VERSION, "record_type": "loom.review-decision", "decision": "GO",
                        "review_subject_identity": built["review_subject_identity"],
                        "package_identity": built["archive_sha256"],
                        "reviewer_provenance": {"type": "independent-human"}}
            decision_path = Path(directory) / "decision.json"; loom.write_json(decision_path, decision)
            fixture.commit()
            planned = loom.verify_plan(fixture.root, freeze_policy, "x", "freeze-check",
                                       decision_path, package, ["src/**"], base)
            self.assertEqual("BLOCKED", planned["state"])
            self.assertEqual("PASSED", planned["freeze_prerequisite_states"]["reviewed_commit_binding"]["state"])
            self.assertEqual("NOT_RUN", planned["freeze_prerequisite_states"]["current_receipts"]["state"])
            approved = loom.verify_run(fixture.root, freeze_policy, "x", "freeze-check",
                                       Path(directory) / "approved-run", None, decision_path,
                                       package, ["src/**"], base)
            self.assertEqual("PASSED", approved["state"])
            self.assertTrue(all(row["state"] == "PASSED"
                                for row in approved["freeze_prerequisite_states"].values()))

    def test_duplicate_dependency_versions_require_exact_qualification(self):
        packages = [
            {"id": "crate@1", "name": "crate", "version": "1.0.0", "source": "registry+a"},
            {"id": "crate@2", "name": "crate", "version": "2.0.0", "source": "registry+a"},
        ]
        both = loom.choose_dependencies(packages, {"crate@1", "crate@2"}, "crate", None, None)
        exact = loom.choose_dependencies(packages, {"crate@1", "crate@2"}, "crate", "2.0.0", "registry+a")
        self.assertEqual(2, len(both)); self.assertEqual(["crate@2"], [row["id"] for row in exact])

    def test_missing_required_selection_and_nonzero_command_fail(self):
        with tempfile.TemporaryDirectory() as directory:
            fixture = Fixture(Path(directory) / "repo"); fixture.write("src/a", b"a"); fixture.commit()
            missing_policy = {"schema_version": loom.SCHEMA_VERSION, "policy_version": "fixture-1", "execution_excludes": [], "environment": {},
                              "lanes": {"x": {"profiles": {"edit": ["missing"]}}},
                              "commands": {"missing": {"argv": ["python", "-c", "print('never')"],
                                  "list_argv": ["python", "-c", "print('0 tests, 0 benchmarks')"],
                                  "required_test_substrings": ["required"], "kind": "cargo-test"}}}
            missing = loom.verify_run(fixture.root, missing_policy, "x", "edit",
                                      Path(directory) / "missing-artifacts")
            self.assertEqual("FAILED", missing["state"])
            self.assertEqual([], missing["results"][0]["test_discovery"]["discovered_full_test_names"])
            fail_policy = {"schema_version": loom.SCHEMA_VERSION, "policy_version": "fixture-1", "execution_excludes": [], "environment": {},
                           "lanes": {"x": {"profiles": {"edit": ["fail"]}}},
                           "commands": {"fail": {"argv": ["python", "-c", "import sys; print('warning: fixture'); sys.exit(7)"], "kind": "command"}}}
            result = loom.verify_run(fixture.root, fail_policy, "x", "edit", Path(directory) / "fail-artifacts")
            self.assertEqual("FAILED", result["state"])
            self.assertEqual(7, result["results"][0]["exit_code"])
            self.assertEqual(["warning: fixture"], result["results"][0]["warnings"])

    def test_timeout_finalizes_receipt_and_never_passes(self):
        with tempfile.TemporaryDirectory() as directory:
            fixture = Fixture(Path(directory) / "repo"); fixture.write("src/a", b"a"); fixture.commit()
            run_policy = {"schema_version": loom.SCHEMA_VERSION, "policy_version": "fixture-1", "execution_excludes": [],
                          "environment": {}, "lanes": {"x": {"profiles": {"edit": ["sleep"]}}},
                          "commands": {"sleep": {"argv": [sys.executable, "-c", "import time; time.sleep(30)"],
                                                  "kind": "command"}}}
            artifacts = Path(directory) / "run"
            result = loom.verify_run(fixture.root, run_policy, "x", "edit", artifacts, .05)
            receipt = json.loads(next(artifacts.glob("*.receipt.json")).read_text())
            self.assertEqual("TIMEOUT", result["state"])
            self.assertEqual("TIMEOUT", receipt["state"])
            self.assertNotEqual("PASSED", receipt["state"])

    def test_concurrent_runs_use_distinct_artifact_directories(self):
        with tempfile.TemporaryDirectory() as directory:
            fixture = Fixture(Path(directory) / "repo"); fixture.write("src/a", b"a"); fixture.commit()
            run_policy = {"schema_version": loom.SCHEMA_VERSION, "policy_version": "fixture-1", "execution_excludes": [],
                          "environment": {}, "lanes": {"x": {"profiles": {"edit": ["ok"]}}},
                          "commands": {"ok": {"argv": [sys.executable, "-c", "print('ok')"], "kind": "command"}}}
            results = []
            def execute(name):
                results.append(loom.verify_run(fixture.root, run_policy, "x", "edit", Path(directory) / name))
            threads = [threading.Thread(target=execute, args=(name,)) for name in ("one", "two")]
            for thread in threads: thread.start()
            for thread in threads: thread.join()
            self.assertEqual(2, len(results)); self.assertTrue(all(row["state"] == "PASSED" for row in results))
            self.assertNotEqual(results[0]["run_id"], results[1]["run_id"])


class PackageTests(unittest.TestCase):
    def make_package(self, root: Path) -> tuple[Fixture, str, Path, str]:
        fixture = Fixture(root / "repo")
        fixture.write("docs/note.md", b"old docs\n")
        fixture.write("src/delete.rs", b"delete me\n")
        fixture.write("src/rename old.rs", b"rename content\n")
        fixture.write("src/keep.rs", b"keep\n")
        base = fixture.commit()
        fixture.write("docs/note.md", b"new docs\n")
        (fixture.root / "src/delete.rs").unlink()
        loom.git(fixture.root, ["mv", "src/rename old.rs", "src/renamed ü.rs"])
        fixture.write("src/new binary.bin", b"\x00\xff\x10\x00")
        before_index = loom.hash_file(loom.index_path(fixture.root))
        package = root / "review.zip"
        result = loom.package_build(fixture.root, base, package, ["docs/**", "src/**"], [], [])
        self.assertEqual("PASSED", result["state"])
        self.assertEqual(before_index, loom.hash_file(loom.index_path(fixture.root)))
        return fixture, base, package, before_index

    def test_full_forward_reverse_text_binary_add_delete_rename(self):
        with tempfile.TemporaryDirectory() as directory:
            fixture, base, package, before_index = self.make_package(Path(directory))
            result = loom.package_verify(package, fixture.root, ["docs/**", "src/**"], base)
            self.assertEqual("PASSED", result["state"])
            self.assertEqual("local-base-verified", result["preimage_verification"])
            self.assertEqual(before_index, loom.hash_file(loom.index_path(fixture.root)))

    def test_identical_inputs_produce_identical_archive_bytes(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); fixture = Fixture(root / "repo")
            fixture.write("src/a.rs", b"before\n"); base = fixture.commit()
            fixture.write("src/a.rs", b"after\n")
            first, second = root / "one.zip", root / "two.zip"
            loom.package_build(fixture.root, base, first, ["src/**"], [], [])
            loom.package_build(fixture.root, base, second, ["src/**"], [], [])
            self.assertEqual(first.read_bytes(), second.read_bytes())

    def test_unrelated_dirty_files_do_not_change_review_subject_identity(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); fixture = Fixture(root / "repo")
            fixture.write("src/reviewed.rs", b"before\n"); fixture.write("notes/local.txt", b"one\n")
            base = fixture.commit(); fixture.write("src/reviewed.rs", b"after\n")
            fixture.write("notes/local.txt", b"unrelated one\n")
            first = loom.package_build(fixture.root, base, root / "one.zip", ["src/**"], ["notes/**"], [])
            fixture.write("notes/local.txt", b"unrelated two\n")
            second = loom.package_build(fixture.root, base, root / "two.zip", ["src/**"], ["notes/**"], [])
            self.assertEqual(first["review_subject_identity"], second["review_subject_identity"])

    def test_tracked_state_is_not_part_of_review_subject_identity(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); fixture = Fixture(root / "repo")
            loom.git(fixture.root, ["commit", "--quiet", "--allow-empty", "-m", "base"])
            base = loom.git(fixture.root, ["rev-parse", "HEAD"]).decode().strip()
            fixture.write("src/new.rs", b"same bytes\n")
            untracked = loom.package_build(fixture.root, base, root / "untracked.zip",
                                           ["src/**"], [], [])
            loom.git(fixture.root, ["add", "src/new.rs"])
            tracked = loom.package_build(fixture.root, base, root / "tracked.zip",
                                         ["src/**"], [], [])
            self.assertEqual(untracked["review_subject_identity"], tracked["review_subject_identity"])

    def test_external_expected_base_is_mandatory_and_exact(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); fixture = Fixture(root / "repo")
            fixture.write("src/a.rs", b"a\n"); base = fixture.commit(); fixture.write("src/a.rs", b"b\n")
            package = root / "review.zip"; loom.package_build(fixture.root, base, package, ["src/**"], [], [])
            with self.assertRaisesRegex(loom.ToolError, "reviewer-supplied expected base"):
                loom.package_verify(package, None, ["src/**"], "0" * 40)
            self.assertEqual("PASSED", loom.package_verify(package, None, ["src/**"], base)["state"])

    def test_approved_package_binds_exact_clean_commit_and_stales_on_byte_or_mode(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); fixture = Fixture(root / "repo")
            fixture.write("src/a.rs", b"before\n"); base = fixture.commit()
            fixture.write("src/a.rs", b"approved\n")
            package = root / "review.zip"
            built = loom.package_build(fixture.root, base, package, ["src/**"], [], [])
            decision = {"schema_version": loom.SCHEMA_VERSION, "record_type": "loom.review-decision", "decision": "GO",
                        "review_subject_identity": built["review_subject_identity"],
                        "package_identity": built["archive_sha256"],
                        "reviewer_provenance": {"type": "independent-human", "reviewer": "fixture"}}
            decision_path = root / "decision.json"; loom.write_json(decision_path, decision)
            fixture.commit()
            approval = loom.validate_review_decision(decision_path, package, fixture.root, ["src/**"], base)
            binding = loom.reviewed_commit_binding(fixture.root, package, approval, ["src/**"], base)
            self.assertEqual("PASSED", binding["state"])

            fixture.write("src/a.rs", b"mutated\n"); fixture.commit()
            byte_stale = loom.reviewed_commit_binding(fixture.root, package, approval, ["src/**"], base)
            self.assertEqual("STALE_APPROVAL", byte_stale["state"])

            fixture.write("src/a.rs", b"approved\n"); fixture.commit()
            loom.git(fixture.root, ["update-index", "--chmod=+x", "src/a.rs"])
            if os.name != "nt":
                os.chmod(fixture.root / "src/a.rs", (fixture.root / "src/a.rs").stat().st_mode | stat.S_IXUSR)
            loom.git(fixture.root, ["commit", "--quiet", "-m", "mode mutation"])
            mode_stale = loom.reviewed_commit_binding(fixture.root, package, approval, ["src/**"], base)
            self.assertEqual("STALE_APPROVAL", mode_stale["state"])

    def test_reviewed_commit_rejects_extra_commits_inside_or_outside_scope(self):
        for extra_path in ("src/unreviewed.rs", "notes/unreviewed.txt"):
            with self.subTest(extra_path=extra_path), tempfile.TemporaryDirectory() as directory:
                root = Path(directory); fixture = Fixture(root / "repo")
                fixture.write("src/a.rs", b"before\n"); fixture.write("notes/base.txt", b"base\n")
                base = fixture.commit(); fixture.write("src/a.rs", b"approved\n")
                package = root / "review.zip"
                built = loom.package_build(fixture.root, base, package, ["src/**"], ["notes/**"], [])
                decision = {"schema_version": loom.SCHEMA_VERSION,
                            "record_type": "loom.review-decision", "decision": "GO",
                            "review_subject_identity": built["review_subject_identity"],
                            "package_identity": built["archive_sha256"],
                            "reviewer_provenance": {"type": "independent-human"}}
                decision_path = root / "decision.json"; loom.write_json(decision_path, decision)
                fixture.commit()
                approval = loom.validate_review_decision(
                    decision_path, package, fixture.root, ["src/**"], base)
                self.assertEqual("PASSED", loom.reviewed_commit_binding(
                    fixture.root, package, approval, ["src/**"], base)["state"])
                fixture.write(extra_path, b"not reviewed\n"); fixture.commit()
                stale = loom.reviewed_commit_binding(
                    fixture.root, package, approval, ["src/**"], base)
                self.assertEqual("STALE_APPROVAL", stale["state"])
                self.assertEqual("HEAD contains unreviewed committed changes", stale["reason"])

    def test_immutable_evidence_is_packaged_hashed_and_subject_bound(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); fixture = Fixture(root / "repo")
            fixture.write("src/a.rs", b"before\n")
            fixture.write("contracts/frozen.md", b"frozen authority\n")
            base = fixture.commit(); fixture.write("src/a.rs", b"after\n")
            package = root / "review.zip"
            built = loom.package_build(fixture.root, base, package, ["src/**"], [], [],
                                       ["frozen-contract=contracts/frozen.md"])
            verified = loom.package_verify(package, fixture.root, ["src/**"], base)
            self.assertEqual(1, verified["evidence"])
            with zipfile.ZipFile(package) as archive:
                provenance = json.loads(archive.read("PROVENANCE.json"))
            evidence = provenance["evidence"][0]
            self.assertEqual("frozen-contract", evidence["role"])
            self.assertEqual("contracts/frozen.md", evidence["repository_path"])
            self.assertEqual(loom.hash_bytes(b"frozen authority\n"), evidence["sha256"])
            changed = [{**evidence, "sha256": "f" * 64}]
            self.assertNotEqual(built["review_subject_identity"],
                                loom.review_subject_identity(provenance["changes"], changed))

            decision = {"schema_version": loom.SCHEMA_VERSION,
                        "record_type": "loom.review-decision", "decision": "GO",
                        "review_subject_identity": built["review_subject_identity"],
                        "package_identity": built["archive_sha256"],
                        "reviewer_provenance": {"type": "independent-human"}}
            decision_path = root / "decision.json"; loom.write_json(decision_path, decision)
            alternate = Fixture(root / "alternate")
            alternate.write("src/a.rs", b"before\n")
            alternate.write("contracts/frozen.md", b"different frozen authority\n")
            alternate_base = alternate.commit(); alternate.write("src/a.rs", b"after\n")
            alternate_package = root / "alternate.zip"
            alternate_built = loom.package_build(
                alternate.root, alternate_base, alternate_package, ["src/**"], [], [],
                ["frozen-contract=contracts/frozen.md"])
            self.assertNotEqual(built["review_subject_identity"],
                                alternate_built["review_subject_identity"])
            with self.assertRaisesRegex(loom.ToolError, "STALE_APPROVAL"):
                loom.validate_review_decision(decision_path, alternate_package, alternate.root,
                                              ["src/**"], alternate_base)

            missing = root / "missing-evidence.zip"
            def omit(files):
                del files[evidence["path"]]
                refresh_manifest(files)
            rewrite_zip(package, missing, omit)
            with self.assertRaisesRegex(loom.ToolError, "unexpected/missing artifact"):
                loom.package_verify(missing, None, ["src/**"], base)

            changed_bytes = root / "changed-evidence.zip"
            def mutate(files):
                files[evidence["path"]] = b"changed authority\n"
                refresh_manifest(files)
            rewrite_zip(package, changed_bytes, mutate)
            with self.assertRaisesRegex(loom.ToolError, "evidence hash mismatch"):
                loom.package_verify(changed_bytes, None, ["src/**"], base)

    def test_dirty_or_changed_evidence_is_rejected_by_builder(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); fixture = Fixture(root / "repo")
            fixture.write("src/a.rs", b"before\n"); fixture.write("contracts/frozen.md", b"old\n")
            base = fixture.commit(); fixture.write("src/a.rs", b"after\n")
            fixture.write("contracts/frozen.md", b"dirty\n")
            with self.assertRaisesRegex(loom.ToolError, "evidence must be unchanged"):
                loom.package_build(fixture.root, base, root / "review.zip", ["src/**"],
                                   ["contracts/**"], [], ["contracts/frozen.md"])

    def test_addition_only_package_has_valid_empty_preimage(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); fixture = Fixture(root / "repo")
            loom.git(fixture.root, ["commit", "--quiet", "--allow-empty", "-m", "base"])
            base = loom.git(fixture.root, ["rev-parse", "HEAD"]).decode().strip()
            fixture.write("docs/new.md", b"new\n")
            package = root / "add-only.zip"
            loom.package_build(fixture.root, base, package, ["docs/**"], [], [])
            self.assertEqual("PASSED", loom.package_verify(package, fixture.root, ["docs/**"], base)["state"])

    def test_missing_untracked_source_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); fixture = Fixture(root / "repo")
            fixture.write("src/a.rs", b"a\n"); base = fixture.commit()
            fixture.write("src/a.rs", b"b\n"); fixture.write("src/untracked.rs", b"u\n")
            with self.assertRaisesRegex(loom.ToolError, "unclassified"):
                loom.package_build(fixture.root, base, root / "x.zip", ["src/a.rs"], [], [])

    def test_hash_valid_markdown_preimage_and_wrong_postimage_are_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); fixture, base, package, _ = self.make_package(root)
            broken = root / "broken.zip"
            def mutate(files):
                provenance = json.loads(files["PROVENANCE.json"])
                row = next(row for row in provenance["changes"] if row.get("path") == "docs/note.md")
                preimage = files["preimages/docs/note.md"]
                files["postimages/docs/note.md"] = preimage
                row["post_sha256"] = loom.hash_bytes(preimage)
                provenance["review_subject_identity"] = loom.review_subject_identity(
                    provenance["changes"], provenance.get("receipts", []))
                files["PROVENANCE.json"] = loom.canonical_json(provenance)
                refresh_manifest(files)
            rewrite_zip(package, broken, mutate)
            with self.assertRaisesRegex(loom.ToolError, "postimage mismatch"):
                loom.package_verify(broken, fixture.root, ["docs/**", "src/**"], base)

    def test_wrong_base_blob_extra_file_and_partial_patch_are_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); fixture, base, package, _ = self.make_package(root)
            variants = []
            def wrong_base(files):
                provenance = json.loads(files["PROVENANCE.json"])
                row = next(row for row in provenance["changes"] if row.get("old_path") == "docs/note.md")
                row["pre_oid"] = "0" * 40
                files["PROVENANCE.json"] = loom.canonical_json(provenance); refresh_manifest(files)
            def extra(files):
                files["unexpected.txt"] = b"extra"; refresh_manifest(files)
            def partial(files):
                files["PATCH.diff"] = files["PATCH.diff"][: len(files["PATCH.diff"]) // 2]; refresh_manifest(files)
            for name, mutation in (("base", wrong_base), ("extra", extra), ("partial", partial)):
                target = root / f"{name}.zip"; rewrite_zip(package, target, mutation); variants.append(target)
            with self.assertRaises(loom.ToolError): loom.package_verify(variants[0], fixture.root, ["docs/**", "src/**"], base)
            with self.assertRaises(loom.ToolError): loom.package_verify(variants[1], fixture.root, ["docs/**", "src/**"], base)
            with self.assertRaises(loom.ToolError): loom.package_verify(variants[2], fixture.root, ["docs/**", "src/**"], base)

    def test_path_traversal_and_case_collision_are_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); fixture, base, package, _ = self.make_package(root)
            traversal = root / "traversal.zip"
            with zipfile.ZipFile(package) as source, zipfile.ZipFile(traversal, "w") as target:
                for info in source.infolist(): target.writestr(info, source.read(info))
                target.writestr("../escape", b"x")
            with self.assertRaisesRegex(loom.ToolError, "unsafe"):
                loom.package_verify(traversal, fixture.root, ["docs/**", "src/**"], base)
            collision = root / "collision.zip"
            with zipfile.ZipFile(package) as source, zipfile.ZipFile(collision, "w") as target:
                for info in source.infolist(): target.writestr(info, source.read(info))
                target.writestr("patch.diff", b"x")
            with self.assertRaisesRegex(loom.ToolError, "case-colliding"):
                loom.package_verify(collision, fixture.root, ["docs/**", "src/**"], base)

    def test_windows_alias_and_device_archive_paths_are_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            for index, name in enumerate(("C:/escape", "C:\\escape", "file.txt:stream", "CON", "trail. ")):
                archive = Path(directory) / f"unsafe-{index}.zip"
                with zipfile.ZipFile(archive, "w") as target:
                    target.writestr(name, b"x")
                with self.assertRaisesRegex(loom.ToolError, "unsafe archive path"):
                    loom.archive_files(archive)

    def test_repo_less_cli_package_verification(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); fixture = Fixture(root / "repo")
            fixture.write("src/a.rs", b"a\n"); base = fixture.commit(); fixture.write("src/a.rs", b"b\n")
            package = root / "review.zip"; loom.package_build(fixture.root, base, package, ["src/**"], [], [])
            process = subprocess.run([sys.executable, str(MODULE_PATH), "package", "verify", str(package),
                                      "--without-local-base", "--expected-task-path", "src/**",
                                      "--expected-base", base],
                                     cwd=root, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            self.assertEqual(0, process.returncode, process.stderr.decode("utf-8", "replace"))

    def test_executable_mode_is_preserved_and_verified(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); fixture = Fixture(root / "repo")
            fixture.write("bin/run", b"old\n"); fixture.commit()
            loom.git(fixture.root, ["update-index", "--chmod=+x", "bin/run"])
            loom.git(fixture.root, ["commit", "--quiet", "-m", "executable mode"])
            base = loom.git(fixture.root, ["rev-parse", "HEAD"]).decode().strip()
            if os.name != "nt":
                os.chmod(fixture.root / "bin/run", (fixture.root / "bin/run").stat().st_mode | stat.S_IXUSR)
            fixture.write("bin/run", b"new\n")
            package = root / "mode.zip"; loom.package_build(fixture.root, base, package, ["bin/**"], [], [])
            with zipfile.ZipFile(package) as archive:
                provenance = json.loads(archive.read("PROVENANCE.json"))
            self.assertEqual("100755", provenance["changes"][0]["post_mode"])
            self.assertEqual("PASSED", loom.package_verify(package, fixture.root, ["bin/**"], base)["state"])

    def test_allowlist_and_incomplete_receipt_fail_closed(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory); fixture = Fixture(root / "repo")
            fixture.write("src/a.rs", b"a\n"); base = fixture.commit(); fixture.write("src/a.rs", b"b\n")
            receipt = {"schema_version": loom.SCHEMA_VERSION, "record_type": "loom.run-receipt", "state": "IN_PROGRESS"}
            receipt_path = root / "receipt.json"; loom.write_json(receipt_path, receipt)
            with self.assertRaisesRegex(loom.ToolError, "incomplete required receipt"):
                loom.package_build(fixture.root, base, root / "bad.zip", ["src/**"], [], [receipt_path])
            package = root / "good.zip"; loom.package_build(fixture.root, base, package, ["src/**"], [], [])
            tampered = root / "tampered.zip"
            def mutate(files):
                provenance = json.loads(files["PROVENANCE.json"])
                provenance["task_path_allowlist"] = ["docs/**"]
                files["PROVENANCE.json"] = loom.canonical_json(provenance); refresh_manifest(files)
            rewrite_zip(package, tampered, mutate)
            with self.assertRaisesRegex(loom.ToolError, "embedded task scope"):
                loom.package_verify(tampered, fixture.root, ["src/**"], base)


class SkillTests(unittest.TestCase):
    def test_five_skills_have_valid_minimal_frontmatter_and_routing(self):
        repo = Path(__file__).parents[3]
        names = ["loom-architecture", "rust-change-gates", "rust-dependency-source",
                 "loom-adversarial-review", "loom-review-package"]
        for name in names:
            text = (repo / ".agents" / "skills" / name / "SKILL.md").read_text(encoding="utf-8")
            self.assertTrue(text.startswith("---\n")); self.assertIn(f"name: {name}\n", text)
            self.assertRegex(text, r"(?m)^description: .+$")
            self.assertIn("loom_dev.py", text)
        for name in ("loom-adversarial-review", "loom-review-package"):
            policy_text = (repo / ".agents" / "skills" / name / "agents" / "openai.yaml").read_text(encoding="utf-8")
            self.assertIn("allow_implicit_invocation: false", policy_text)
        architecture = (repo / ".agents" / "skills" / "loom-architecture" / "SKILL.md").read_text(encoding="utf-8")
        self.assertIn("semantic boundaries", architecture)
        self.assertIn("Skip it for unrelated formatting", architecture)


if __name__ == "__main__":
    unittest.main()
