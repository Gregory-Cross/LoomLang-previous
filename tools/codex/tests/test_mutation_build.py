"""Tests for tools.codex.mutation_build (stdlib only, no bare assert)."""
import os
import hashlib
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest import mock

_HERE = os.path.dirname(os.path.abspath(__file__))
_HELPER_DIR = os.path.dirname(_HERE)
if _HELPER_DIR not in sys.path:
    sys.path.insert(0, _HELPER_DIR)
import mutation_build
from mutation_build import IsolatedBuildError


class MutationBuildTests(unittest.TestCase):
    def setUp(self):
        self.root = tempfile.mkdtemp(prefix="ei23-mb-")
        self.positive = os.path.join(self.root, "positive-target")
        self.mutant = os.path.join(self.root, "mutant-target")
        os.mkdir(self.positive)
        os.mkdir(self.mutant)
        self.source = os.path.join(self.root, "source")
        os.mkdir(self.source)
        Path(self.source, "Cargo.toml").write_text("fixture", encoding="utf-8")
        self.inventory = {"Cargo.toml": hashlib.sha256(b"fixture").hexdigest()}
        self.config = {"toolchain": "test-only compiler identity"}
        self.addCleanup(shutil.rmtree, self.root, True)

    def test_route_positive_selects_positive_target(self):
        env = mutation_build.build_environment(
            "positive", self.positive, self.mutant, base_env={}
        )
        self.assertEqual(env["CARGO_TARGET_DIR"], self.positive)
        argv = mutation_build.build_argv(
            "positive", self.positive, self.mutant, ["cargo", "test", "--no-run"]
        )
        self.assertEqual(argv[-2:], ["--target-dir", self.positive])

    def test_route_mutant_selects_mutant_target(self):
        env = mutation_build.build_environment(
            "mutant", self.positive, self.mutant, base_env={}
        )
        self.assertEqual(env["CARGO_TARGET_DIR"], self.mutant)
        argv = mutation_build.build_argv(
            "mutant", self.positive, self.mutant, ["cargo", "test", "--no-run"]
        )
        self.assertEqual(argv[-2:], ["--target-dir", self.mutant])

    def test_unknown_role_rejects(self):
        with self.assertRaises(IsolatedBuildError):
            mutation_build.validate_target_dirs("other", self.positive, self.mutant)

    def test_empty_paths_reject(self):
        with self.assertRaises(IsolatedBuildError):
            mutation_build.validate_target_dirs("positive", "", self.mutant)
        with self.assertRaises(IsolatedBuildError):
            mutation_build.validate_target_dirs("positive", self.positive, "   ")

    def test_relative_paths_reject(self):
        with self.assertRaises(IsolatedBuildError):
            mutation_build.validate_target_dirs("positive", "rel/dir", self.mutant)
        with self.assertRaises(IsolatedBuildError):
            mutation_build.validate_target_dirs("positive", self.positive, "rel/dir")

    def test_identical_paths_reject(self):
        with self.assertRaises(IsolatedBuildError):
            mutation_build.validate_target_dirs("positive", self.positive, self.positive)

    def test_normalized_alias_rejects(self):
        alias = os.path.join(self.positive, "..", "positive-target")
        self.assertTrue(os.path.isabs(alias))
        with self.assertRaises(IsolatedBuildError):
            mutation_build.validate_target_dirs("positive", alias, self.positive)

    def test_nested_overlap_rejects(self):
        child = os.path.join(self.positive, "child")
        mutant_child = os.path.join(self.mutant, "child")
        with self.assertRaises(IsolatedBuildError):
            mutation_build.validate_target_dirs("positive", self.positive, child)
        with self.assertRaises(IsolatedBuildError):
            mutation_build.validate_target_dirs("positive", child, self.positive)
        with self.assertRaises(IsolatedBuildError):
            mutation_build.validate_target_dirs("mutant", self.mutant, mutant_child)
        with self.assertRaises(IsolatedBuildError):
            mutation_build.validate_target_dirs("mutant", mutant_child, self.mutant)

    def test_symlink_alias_rejects(self):
        link = os.path.join(self.root, "positive-link")
        try:
            os.symlink(self.positive, link, target_is_directory=True)
        except (OSError, NotImplementedError) as exc:
            self.skipTest("symlinks unavailable: %s" % (exc,))
            return
        with self.assertRaises(IsolatedBuildError):
            mutation_build.validate_target_dirs("positive", self.positive, link)

    def test_windows_case_alias_rejects(self):
        if os.name != "nt":
            self.skipTest("Windows case-alias check needs Windows")
            return
        other = self.positive.swapcase()
        if other == self.positive:
            self.skipTest("path has no cased characters")
            return
        with self.assertRaises(IsolatedBuildError):
            mutation_build.validate_target_dirs("positive", self.positive, other)

    def test_inherited_target_overridden_without_mutating(self):
        base = {
            "CARGO_TARGET_DIR": os.path.join(self.root, "shared"),
            "CARGO_NET_OFFLINE": "true",
            "CARGO_BUILD_JOBS": "2",
            "CUSTOM_KEEP": "keep-me",
        }
        snapshot = dict(base)
        env = mutation_build.build_environment(
            "mutant", self.positive, self.mutant, base_env=base
        )
        self.assertEqual(env["CARGO_TARGET_DIR"], self.mutant)
        self.assertEqual(env["CARGO_NET_OFFLINE"], "true")
        self.assertEqual(env["CARGO_BUILD_JOBS"], "2")
        self.assertEqual(env["CUSTOM_KEEP"], "keep-me")
        self.assertEqual(base, snapshot)

    def test_no_directories_created_during_validation(self):
        fresh_pos = os.path.join(self.root, "fresh-positive")
        fresh_mut = os.path.join(self.root, "fresh-mutant")
        selected = mutation_build.validate_target_dirs(
            "positive", fresh_pos, fresh_mut
        )
        self.assertEqual(selected, fresh_pos)
        self.assertFalse(os.path.exists(fresh_pos))
        self.assertFalse(os.path.exists(fresh_mut))

    def test_cli_conflicts_reject(self):
        bad_argvs = [
            ["cargo", "test", "--target-dir", self.root],
            ["cargo", "test", "--target-dir=" + self.root],
            ["cargo", "test", "--config", "build.jobs=2"],
            ["cargo", "test", "--config=build.jobs=2"],
            ["cargo", "test", "-c", "build.jobs=2"],
            ["cargo", "test", "-cbuild.jobs=2"],
            ["cargo", "test", "--", "--ignored"],
        ]
        for bad in bad_argvs:
            with self.assertRaises(IsolatedBuildError, msg="argv=%r" % (bad,)):
                mutation_build.build_argv("positive", self.positive, self.mutant, bad)

    def test_rejected_cases_never_invoke_subprocess(self):
        runner = mock.Mock()
        bad_calls = [
            ("other", self.positive, self.mutant, ["cargo", "test"]),
            ("positive", self.positive, self.positive, ["cargo", "test"]),
            ("positive", "rel", self.mutant, ["cargo", "test"]),
            ("positive", self.positive, self.mutant, ["cargo", "test", "--"]),
            ("positive", self.positive, self.mutant,
             ["cargo", "test", "--target-dir", self.root]),
            ("positive", self.positive, self.mutant,
             ["cargo", "test", "--config", "x=1"]),
        ]
        for role, pos, mut, argv in bad_calls:
            runner.reset_mock()
            with self.assertRaises(IsolatedBuildError):
                mutation_build.run_cargo_build(
                    role, pos, mut, argv, cwd=self.root,
                    base_env={}, runner=runner,
                )
            runner.assert_not_called()

    def test_valid_launch_argv_cwd_env_checked_by_mock(self):
        completed = subprocess.CompletedProcess(
            args=[], returncode=0, stdout="ok", stderr=""
        )
        runner = mock.Mock(return_value=completed)
        base = {"CARGO_TARGET_DIR": "shared", "KEEP": "1"}
        cargo_argv = ["cargo", "test", "--lib", "--no-run",
                      "--offline", "--locked", "-j", "2"]
        result = mutation_build.run_cargo_build(
            "positive", self.positive, self.mutant, cargo_argv,
            cwd=self.source, base_env=base, runner=runner,
            source_files=self.inventory, configuration=self.config,
            stdout=None, stderr=None,
        )
        self.assertIs(result, completed)
        runner.assert_called_once()
        call_args, call_kwargs = runner.call_args
        sent_argv = call_args[0]
        self.assertEqual(sent_argv[: len(cargo_argv)], cargo_argv)
        selected = mutation_build._canonical(self.positive)
        self.assertEqual(sent_argv[-2:], ["--target-dir", selected])
        self.assertEqual(call_kwargs["cwd"], self.source)
        self.assertEqual(call_kwargs["env"]["CARGO_TARGET_DIR"], selected)
        self.assertEqual(call_kwargs["env"]["KEEP"], "1")
        self.assertEqual(base["CARGO_TARGET_DIR"], "shared")

    def test_nonzero_result_preserved(self):
        completed = subprocess.CompletedProcess(
            args=[], returncode=101, stdout="out", stderr="fail"
        )
        runner = mock.Mock(return_value=completed)
        result = mutation_build.run_cargo_build(
            "mutant", self.positive, self.mutant, ["cargo", "test", "--no-run"],
            cwd=self.source, base_env={}, runner=runner,
            source_files=self.inventory, configuration=self.config,
        )
        self.assertEqual(result.returncode, 101)
        self.assertEqual(result.stdout, "out")
        self.assertEqual(result.stderr, "fail")

    @unittest.skipUnless(os.name == "nt", "Windows drive-relative paths")
    def test_rooted_and_drive_relative_paths_reject_before_launch(self):
        for relative in ("\\muse-build", "/muse-build", "C:muse-build"):
            for pos, mut in ((relative, self.mutant), (self.positive, relative)):
                with self.subTest(pos=pos, mut=mut):
                    runner = mock.Mock()
                    with self.assertRaises(IsolatedBuildError):
                        mutation_build.run_cargo_build(
                            "positive", pos, mut, ["cargo", "test", "--no-run"],
                            cwd=self.root, base_env={}, runner=runner)
                    runner.assert_not_called()

    def test_shell_and_executable_overrides_reject_before_launch(self):
        for override in ({"shell": True}, {"executable": "different-program"}):
            with self.subTest(override=override):
                runner = mock.Mock()
                with self.assertRaises(IsolatedBuildError):
                    mutation_build.run_cargo_build(
                        "positive", self.positive, self.mutant,
                        ["cargo", "test", "--no-run"], base_env={},
                        runner=runner, **override)
                runner.assert_not_called()

    def launch(self, target=None, runner=None, **updates):
        args = dict(cwd=self.source, source_files=self.inventory,
                    configuration=self.config, base_env={}, runner=runner or mock.Mock())
        args.update(updates)
        return mutation_build.run_source_build(
            target or self.positive, ["cargo", "test", "--no-run"], **args)

    def test_any_source_subject_can_reuse_only_its_exact_claim(self):
        runner = mock.Mock()
        self.launch(runner=runner)
        self.launch(runner=runner)
        self.assertEqual(runner.call_count, 2)
        self.assertTrue(Path(self.positive, mutation_build.SUBJECT_MARKER).is_file())
        Path(self.source, "Cargo.toml").write_text("counterfactual", encoding="utf-8")
        changed = {"Cargo.toml": hashlib.sha256(b"counterfactual").hexdigest()}
        runner.reset_mock()
        with self.assertRaises(IsolatedBuildError):
            self.launch(runner=runner, source_files=changed)
        runner.assert_not_called()

    def test_changed_configuration_environment_or_cwd_rejects(self):
        self.launch()
        other = os.path.join(self.root, "scratch-source")
        shutil.copytree(self.source, other)
        for update in ({"configuration": {"toolchain": "different"}},
                       {"base_env": {"RUSTFLAGS": "different"}}, {"cwd": other}):
            with self.subTest(update=update):
                runner = mock.Mock()
                with self.assertRaises(IsolatedBuildError):
                    self.launch(runner=runner, **update)
                runner.assert_not_called()

    def test_existing_unbound_target_rejects_without_deleting_artifacts(self):
        retained = Path(self.positive, "old-executable")
        retained.write_bytes(b"preserved")
        runner = mock.Mock()
        with self.assertRaises(IsolatedBuildError):
            self.launch(runner=runner)
        runner.assert_not_called()
        self.assertEqual(retained.read_bytes(), b"preserved")

    def test_stale_or_absent_inventory_rejects_before_claim_or_launch(self):
        for inventory in (None, {}, {"Cargo.toml": "0" * 64}, {"absent": "0" * 64},
                          {"../outside": "0" * 64}):
            runner = mock.Mock()
            with self.subTest(inventory=inventory):
                with self.assertRaises(IsolatedBuildError):
                    self.launch(runner=runner, source_files=inventory)
                runner.assert_not_called()
        self.assertFalse(Path(self.positive, mutation_build.SUBJECT_MARKER).exists())

    def test_changed_source_during_build_rejects_the_result(self):
        def alter(*args, **kwargs):
            Path(self.source, "Cargo.toml").write_text("changed", encoding="utf-8")
            return subprocess.CompletedProcess(args[0], 0)
        with self.assertRaises(IsolatedBuildError):
            self.launch(runner=alter)

    def test_changed_configuration_during_build_rejects_the_result(self):
        self.config['nested'] = {'features': ['default']}
        def alter(*args, **kwargs):
            self.config['nested']['features'].append('different')
            return subprocess.CompletedProcess(args[0], 0)
        with self.assertRaises(IsolatedBuildError):
            self.launch(runner=alter)

    def test_nested_claim_and_source_overlap_reject(self):
        self.launch()
        for path in (os.path.join(self.positive, "nested"), self.source):
            runner = mock.Mock()
            with self.assertRaises(IsolatedBuildError):
                self.launch(path, runner=runner)
            runner.assert_not_called()

    def test_subject_selection_distinguishes_counterfactual_and_configuration(self):
        common = dict(cwd=self.source, source_files=self.inventory,
                      configuration=self.config, base_env={})
        argv = ["cargo", "test", "--no-run"]
        first = mutation_build.source_target_dir(self.root, argv, **common)
        second = mutation_build.source_target_dir(self.root, argv, **common)
        self.assertEqual(first, second)
        self.assertFalse(Path(first).exists())
        common['configuration'] = {"features": "all"}
        self.assertNotEqual(first, mutation_build.source_target_dir(self.root, argv, **common))

    def test_corrupted_marker_fails_closed(self):
        self.launch()
        Path(self.positive, mutation_build.SUBJECT_MARKER).write_text("partial", encoding="utf-8")
        runner = mock.Mock()
        with self.assertRaises(IsolatedBuildError):
            self.launch(runner=runner)
        runner.assert_not_called()

    def test_alternate_manifest_cannot_escape_bound_cwd(self):
        runner = mock.Mock()
        with self.assertRaises(IsolatedBuildError):
            mutation_build.run_source_build(self.positive,
                ["cargo", "test", "--manifest-path=other/Cargo.toml"],
                cwd=self.source, source_files=self.inventory, configuration=self.config,
                base_env={}, runner=runner)
        runner.assert_not_called()


if __name__ == "__main__":
    unittest.main()
