from __future__ import annotations

import importlib.util
import json
import os
import tempfile
import unittest
from pathlib import Path
from unittest import mock


def module(name):
    spec = importlib.util.spec_from_file_location(name, Path(__file__).parents[1] / (name + ".py"))
    value = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(value)
    return value


loom = module("loom_dev")
cc = module("context_cache")


class ContextCacheTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.home = Path(self.temp.name)
        self.repo = self.home / "repo"
        self.repo.mkdir()
        loom.run(["git", "init", "--quiet"], self.repo)
        for key, value in (("user.name", "Fixture"), ("user.email", "fixture@example.invalid"),
                           ("core.autocrlf", "false")):
            loom.git(self.repo, ["config", key, value])
        self.write("src/a.rs", b"fn a() {\n    old();\n}\n")
        self.write("src/b.rs", b"fn same() {}\n")
        self.commit()
        self.cache = cc.Cache(loom, self.repo, self.home / "cache")

    def write(self, name, data):
        path = self.repo / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)

    def commit(self):
        loom.git(self.repo, ["add", "-A"])
        loom.git(self.repo, ["commit", "--quiet", "-m", "fixture"])

    def capture(self, scopes=None):
        return self.cache.capture(scopes or ["src"])[0]

    def test_unchanged_head_dirty_baseline_and_untracked(self):
        self.write("src/a.rs", b"dirty baseline\n")
        self.write("src/new.rs", b"new file\n")
        base = self.capture()
        head = loom.git(self.repo, ["rev-parse", "HEAD"])
        self.write("src/a.rs", b"second dirty state\n")
        result = self.cache.delta(base)
        self.assertEqual(head, loom.git(self.repo, ["rev-parse", "HEAD"]))
        self.assertEqual(result["total_changes"], 1)
        old = result["changes"][0]["old"]
        self.assertEqual(self.cache.blob(old["sha256"]), b"dirty baseline\n")
        self.assertIn("src/new.rs", self.cache.files(self.cache.load("snapshots", base)))

    def test_snapshot_is_deterministic_and_does_not_mark_seen(self):
        first = self.capture()
        self.assertEqual(first, self.capture())
        self.assertFalse((self.cache.base / "receipts").exists())

    def test_add_delete_rename_and_no_implicit_baseline_advance(self):
        base = self.capture()
        (self.repo / "src/b.rs").rename(self.repo / "src/c.rs")
        result = self.cache.delta(base)
        self.assertEqual({(r["path"], r["change"]) for r in result["changes"]},
                         {("src/b.rs", "D"), ("src/c.rs", "A")})
        self.assertEqual(result["delta"], self.cache.delta(base)["delta"])

    def test_commit_known_bytes_is_metadata_not_source_change(self):
        self.write("src/a.rs", b"known dirty\n")
        base = self.capture()
        self.commit()
        result = self.cache.delta(base)
        self.assertTrue(result["metadata_changed"])
        self.assertEqual(result["changes"][0]["change"], "GIT_METADATA_ONLY")

    def test_mode_change(self):
        base = self.capture()
        loom.git(self.repo, ["update-index", "--chmod=+x", "src/a.rs"])
        result = self.cache.delta(base)
        self.assertEqual(result["total_changes"], 1)
        self.assertEqual(result["changes"][0]["new"]["index_mode"], "100755")
        if os.name == "nt":
            with self.assertRaisesRegex(loom.ToolError, "STALE_CURRENT_FILE"):
                self.cache.show(base, None, "src/a.rs", 1, 1, None, "test")

    def test_missing_blob_and_corrupt_blob_fail_closed(self):
        base = self.capture()
        row = self.cache.files(self.cache.load("snapshots", base))["src/a.rs"]
        blob = self.cache.base / "blobs" / row["sha256"]
        blob.write_bytes(b"corrupted")
        with self.assertRaisesRegex(loom.ToolError, "BLOB_HASH"):
            self.cache.delta(base)
        blob.unlink()
        with self.assertRaisesRegex(loom.ToolError, "BASELINE_CONTENT_UNAVAILABLE"):
            self.cache.delta(base)

    def test_corrupt_record_and_cross_worktree(self):
        base = self.capture()
        path = self.cache.base / "snapshots" / base
        original = path.read_bytes()
        path.write_bytes(b"{}")
        with self.assertRaisesRegex(loom.ToolError, "RECORD_HASH"):
            self.cache.load("snapshots", base)
        value = json.loads(original)
        value["binding"]["resolved_toplevel"] = "another-repo"
        data = loom.canonical_json(value)
        identity = self.cache.put("snapshots", data)
        with self.assertRaisesRegex(loom.ToolError, "WORKTREE_MISMATCH"):
            self.cache.load("snapshots", identity)

    def test_missing_scope_and_windows_paths_reject(self):
        with self.assertRaisesRegex(loom.ToolError, "EMPTY_OR_EXCLUDED_SCOPE"):
            self.cache.capture(["src", "missing"])
        for scope in ("missing", "../src", "C:/escape", "a:stream", "CON", "src/../src", ".git"):
            with self.subTest(scope=scope), self.assertRaises(loom.ToolError):
                self.cache.capture([scope])

    def test_external_cache_required(self):
        for destination in (self.repo / "cache", self.repo / ".git/cache", self.home):
            with self.subTest(destination=destination), self.assertRaises(loom.ToolError):
                cc.Cache(loom, self.repo, destination)

    def test_other_repository_cache_rejects(self):
        other = self.home / "other"
        other.mkdir()
        loom.run(["git", "init", "--quiet"], other)
        with self.assertRaisesRegex(loom.ToolError, "ANOTHER_WORKTREE"):
            cc.Cache(loom, self.repo, other / "cache")
        with self.assertRaisesRegex(loom.ToolError, "EXTERNAL"):
            cc.Cache(loom, self.repo, other / ".git/cache")

    def test_sensitive_and_ignored_inputs_not_cached(self):
        self.write("src/.env", b"secret\n")
        self.write("src/ignored.txt", b"private ignored\n")
        self.write(".gitignore", b"src/ignored.txt\n")
        base = self.capture()
        snap = self.cache.load("snapshots", base)
        self.assertEqual(snap["excluded"], [{"path": "src/.env", "reason": "SENSITIVE_NAME"}])
        self.assertNotIn("src/ignored.txt", self.cache.files(snap))

    def test_capture_mutation_and_membership_change_reject(self):
        original = self.cache.census
        count = 0
        def changing(scopes):
            nonlocal count
            result = original(scopes)
            count += 1
            if count == 1:
                self.write("src/arrived.rs", b"new member\n")
            return result
        with mock.patch.object(self.cache, "census", side_effect=changing):
            with self.assertRaisesRegex(loom.ToolError, "SOURCE_CHANGED_DURING_CAPTURE"):
                self.capture()

    def test_publication_mutation_reject(self):
        original = self.cache.record
        def changing(kind, payload):
            result = original(kind, payload)
            self.write("src/a.rs", b"changed during publication\n")
            return result
        with mock.patch.object(self.cache, "record", side_effect=changing):
            with self.assertRaisesRegex(loom.ToolError, "SOURCE_CHANGED_DURING_PUBLICATION"):
                self.capture()

    def test_hunk_display_receipt_and_change_outside_range(self):
        base = self.capture()
        self.write("src/a.rs", b"fn a() {\n    new();\n}\n")
        delta = self.cache.delta(base)
        hunk = delta["changes"][0]["hunks"][0]["id"]
        shown = self.cache.show(None, delta["delta"], "src/a.rs", None, None, hunk, "test")
        self.assertIn("old();", shown["segments"][0]["text"])
        self.assertIn("new();", shown["segments"][1]["text"])
        receipt = self.cache.receipt(shown["receipt"])
        self.assertEqual(receipt["conclusion_status"], "NOT_ESTABLISHED")
        self.write("src/a.rs", b"fn a() {\n    new();\n}\n// other change\n")
        self.assertEqual(self.cache.receipt(shown["receipt"])["byte_status"], "STALE_BYTES")
        with self.assertRaisesRegex(loom.ToolError, "STALE_CURRENT_FILE"):
            self.cache.show(delta["current"], None, "src/a.rs", 1, 1, None, "test")

    def test_identically_named_helpers_remain_path_bound(self):
        self.write("src/B/helper.rs", b"fn same() { b(); }\n")
        self.write("src/D/helper.rs", b"fn same() { d(); }\n")
        base = self.capture()
        b = self.cache.show(base, None, "src/B/helper.rs", 1, 1, None, "B")
        d = self.cache.show(base, None, "src/D/helper.rs", 1, 1, None, "D")
        self.assertNotEqual(b["receipt"], d["receipt"])
        self.assertIn("d();", d["segments"][0]["text"])

    def test_binary_diff_and_display_limit(self):
        base = self.capture()
        self.write("src/a.rs", b"\0binary")
        result = self.cache.delta(base)
        self.assertEqual(result["changes"][0]["kind"], "BINARY")
        with self.assertRaisesRegex(loom.ToolError, "BINARY_CONTENT"):
            self.cache.show(result["current"], None, "src/a.rs", 1, 1, None, "test")
        self.write("src/a.rs", b"x" * (cc.MAX_OUTPUT + 1))
        base = self.capture()
        with self.assertRaisesRegex(loom.ToolError, "DISPLAY_LIMIT"):
            self.cache.show(base, None, "src/a.rs", 1, 1, None, "test")

    def test_line_endings_and_no_final_newline_preserved(self):
        self.write("src/a.rs", b"one\r\ntwo")
        base = self.capture()
        shown = self.cache.show(base, None, "src/a.rs", 1, 2, None, "test")
        self.assertEqual(shown["segments"][0]["text"], "one\r\ntwo")

    def test_diff_limit_falls_back_explicitly(self):
        base = self.capture()
        self.write("src/a.rs", b"different\n")
        with mock.patch.object(cc, "MAX_DIFF_PRODUCT", 0):
            result = self.cache.delta(base)
        self.assertEqual(result["changes"][0]["kind"], "RANGE_ONLY_DIFF_LIMIT")

    def test_source_and_cache_budgets(self):
        with mock.patch.object(cc, "MAX_FILE", 2):
            with self.assertRaisesRegex(loom.ToolError, "LIMIT"):
                self.capture()
        with mock.patch.object(cc, "MAX_CACHE", 1):
            with self.assertRaisesRegex(loom.ToolError, "CAPACITY"):
                self.capture()

    def test_symlink_rejection_when_host_allows_creation(self):
        source = self.repo / "src/a.rs"
        link = self.repo / "src/link.rs"
        try:
            link.symlink_to(source)
        except OSError:
            self.skipTest("host does not permit symlink creation")
        with self.assertRaisesRegex(loom.ToolError, "SYMLINK"):
            self.capture()

    def test_writer_lock_and_duplicate_json_keys(self):
        lock = self.cache.lock()
        with self.assertRaisesRegex(loom.ToolError, "CACHE_BUSY"):
            self.cache.lock()
        lock.unlink()
        data = b'{"schema":"a","schema":"b"}'
        identity = self.cache.put("snapshots", data)
        with self.assertRaisesRegex(loom.ToolError, "DUPLICATE_CACHE_JSON_KEY"):
            self.cache.load("snapshots", identity)

    def test_reparse_guard_without_host_symlink_privilege(self):
        from types import SimpleNamespace
        with mock.patch.object(Path, "lstat", return_value=SimpleNamespace(st_mode=0, st_file_attributes=0x400)):
            with self.assertRaisesRegex(loom.ToolError, "REPARSE"):
                self.cache.no_links(self.repo / "src")

    def test_pagination_and_deletion_receipt(self):
        base = self.capture()
        shown = self.cache.show(base, None, "src/a.rs", 1, 1, None, "test")
        (self.repo / "src/a.rs").unlink()
        (self.repo / "src/b.rs").unlink()
        delta = self.cache.delta(base, limit=1)
        self.assertEqual(delta["total_changes"], 2)
        self.assertEqual(delta["next_offset"], 1)
        self.assertEqual(self.cache.receipt(shown["receipt"])["byte_status"], "STALE_BYTES")

    def test_preserves_dirty_source_real_index_and_head(self):
        self.write("src/a.rs", b"user staged\n")
        loom.git(self.repo, ["add", "src/a.rs"])
        self.write("src/a.rs", b"user unstaged\n")
        self.write("src/untracked.rs", b"user untracked\n")
        before = (loom.hash_file(loom.index_path(self.repo)), loom.status(self.repo),
                  loom.git(self.repo, ["rev-parse", "HEAD"]))
        base = self.capture()
        self.cache.delta(base)
        self.cache.show(base, None, "src/a.rs", 1, 1, None, "test")
        self.assertEqual(before, (loom.hash_file(loom.index_path(self.repo)), loom.status(self.repo),
                                 loom.git(self.repo, ["rev-parse", "HEAD"])))
        self.assertEqual((self.repo / "src/a.rs").read_bytes(), b"user unstaged\n")

    def test_cli_subcommands_and_original_context_parser(self):
        parser = loom.build_parser()
        self.assertEqual(parser.parse_args(["context", "--lane", "i2pa-r1"]).lane, "i2pa-r1")
        args = parser.parse_args(["--repo", str(self.repo), "context", "snapshot", "--scope", "src",
                                 "--cache-dir", str(self.home / "cache")])
        result = cc.dispatch(loom, args)
        self.assertEqual(result["state"], "PASSED")
        self.assertFalse((self.home / "cache/writer.lock").exists())

    def test_cli_json_cannot_write_repository_or_cache_objects(self):
        parser = loom.build_parser()
        before = (self.repo / "src/a.rs").read_bytes()
        for output in (self.repo / "src/a.rs", self.home / "cache/writer.lock"):
            args = parser.parse_args(["--repo", str(self.repo), "--json", str(output), "context", "snapshot",
                                     "--scope", "src", "--cache-dir", str(self.home / "cache")])
            with self.assertRaises(loom.ToolError):
                cc.dispatch(loom, args)
        self.assertEqual(before, (self.repo / "src/a.rs").read_bytes())


if __name__ == "__main__":
    unittest.main()
