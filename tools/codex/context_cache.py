"""Bounded context routing, never review/semantic authority. Standard library only."""
from __future__ import annotations

import difflib
import json
import os
import re
import stat
from pathlib import Path

SCHEMA = "loom.context-cache.v1"
MAX_FILE = 2 * 1024 * 1024
MAX_TOTAL = 32 * 1024 * 1024
MAX_FILES = 2000
MAX_CACHE = 128 * 1024 * 1024
MAX_RECORD = 4 * 1024 * 1024
MAX_OUTPUT = 24000
MAX_DIFF_PRODUCT = 2_000_000


class Cache:
    def __init__(self, api, repo: Path, directory: Path):
        self.a = api
        self.repo = api.repo_root(repo)
        raw = directory.absolute()
        if any(part.casefold() == ".git" for part in raw.parts):
            self.fail("CACHE_MUST_BE_EXTERNAL")
        self.no_links(raw)
        self.root = raw.resolve()
        identity = api.repository_identity(self.repo)
        self.binding = {k: identity[k] for k in (
            "resolved_toplevel", "resolved_git_dir", "resolved_git_common_dir", "git_object_format")}
        for key in ("resolved_toplevel", "resolved_git_dir", "resolved_git_common_dir"):
            protected = Path(self.binding[key]).resolve()
            if self.root == protected or protected in self.root.parents or self.root in protected.parents:
                self.fail("CACHE_MUST_BE_EXTERNAL")
        nearest = self.root
        while not nearest.exists():
            nearest = nearest.parent
        probe = api.run(["git", "rev-parse", "--is-inside-work-tree"], nearest, check=False)
        if probe.returncode == 0 and probe.stdout.strip() == b"true":
            self.fail("CACHE_INSIDE_ANOTHER_WORKTREE")
        probe = api.run(["git", "rev-parse", "--is-inside-git-dir"], nearest, check=False)
        if probe.returncode == 0 and probe.stdout.strip() == b"true":
            self.fail("CACHE_INSIDE_GIT_METADATA")
        self.namespace = api.hash_bytes(api.canonical_json(self.binding))
        self.base = self.root / self.namespace
        self.producer = {"module": api.hash_file(Path(__file__)), "toolkit": api.toolkit_source_identity()}

    def fail(self, message, state="BLOCKED"):
        raise self.a.ToolError(state, message)

    def no_links(self, path):
        for part in [path, *path.parents]:
            try:
                info = part.lstat()
            except FileNotFoundError:
                continue
            if stat.S_ISLNK(info.st_mode) or getattr(info, "st_file_attributes", 0) & 0x400:
                self.fail("SYMLINK_OR_REPARSE_POINT_UNSUPPORTED")

    def path(self, value):
        result = self.a.relpath(value)
        if result != value or any(p.lower() == ".git" for p in Path(result).parts):
            self.fail("NONCANONICAL_OR_GIT_PATH")
        return result

    def source(self, path):
        full = self.repo / self.path(path)
        self.no_links(full)
        if self.repo not in full.resolve().parents:
            self.fail("SOURCE_PATH_ESCAPE")
        return full

    def digest(self, value):
        return self.a.hash_bytes(self.a.canonical_json(value))

    def identifier(self, value):
        if not re.fullmatch(r"[0-9a-f]{64}", value):
            self.fail("INVALID_CACHE_ID")
        return value

    def read_bytes(self, path, limit):
        self.no_links(path)
        if not path.is_file():
            self.fail("BASELINE_CONTENT_UNAVAILABLE: " + path.name)
        with path.open("rb") as handle:
            value = handle.read(limit + 1)
        if len(value) > limit:
            self.fail("CACHE_INPUT_LIMIT_EXCEEDED")
        return value

    def put(self, kind, data):
        if len(data) > (MAX_FILE if kind == "blobs" else MAX_RECORD):
            self.fail("CACHE_RECORD_LIMIT_EXCEEDED")
        identity = self.a.hash_bytes(data)
        path = self.base / kind / identity
        self.no_links(path)
        if path.exists():
            if self.read_bytes(path, max(MAX_FILE, MAX_RECORD)) != data:
                self.fail("CACHE_CONTENT_COLLISION_OR_CORRUPTION")
            return identity
        self.a.atomic_write(path, data)
        return identity

    def record(self, kind, payload):
        return self.put(kind, self.a.canonical_json({
            "schema": SCHEMA, "kind": kind, "binding": self.binding, **payload}))

    def load(self, kind, identity):
        data = self.read_bytes(self.base / kind / self.identifier(identity), MAX_RECORD)
        if self.a.hash_bytes(data) != identity:
            self.fail("CACHE_RECORD_HASH_MISMATCH")
        def unique_pairs(pairs):
            output = {}
            for key, value in pairs:
                if key in output:
                    self.fail("DUPLICATE_CACHE_JSON_KEY")
                output[key] = value
            return output
        result = json.loads(data, object_pairs_hook=unique_pairs)
        if result.get("schema") != SCHEMA or result.get("kind") != kind or result.get("binding") != self.binding:
            self.fail("CACHE_SCHEMA_OR_WORKTREE_MISMATCH")
        return result

    def blob(self, identity):
        data = self.read_bytes(self.base / "blobs" / self.identifier(identity), MAX_FILE)
        if self.a.hash_bytes(data) != identity:
            self.fail("CACHE_BLOB_HASH_MISMATCH")
        return data

    def lock(self):
        # One writer per external cache. No locks or metadata in the repository.
        self.no_links(self.root)
        self.root.mkdir(parents=True, exist_ok=True, mode=0o700)
        path = self.root / "writer.lock"
        self.no_links(path)
        try:
            handle = path.open("x")
        except FileExistsError:
            self.fail("CACHE_BUSY_OR_INTERRUPTED_WRITER; inspect external writer.lock", "BUSY")
        handle.write(str(os.getpid()))
        handle.close()
        return path

    def capacity(self, addition):
        size = 0
        count = 0
        for directory, dirs, files in os.walk(self.root, followlinks=False):
            for name in dirs + files:
                path = Path(directory) / name
                self.no_links(path)
                count += 1
                if count > 20000:
                    self.fail("CACHE_ENTRY_LIMIT_EXCEEDED")
                if path.is_file():
                    size += path.stat().st_size
        if size + addition > MAX_CACHE:
            self.fail("CACHE_CAPACITY_EXCEEDED; choose a new external cache or archive the old one")

    def metadata(self):
        identity = self.a.repository_identity(self.repo)
        return {k: identity[k] for k in ("head_object_id", "branch_ref_state", "current_index_sha256",
                                        "current_index_content_sha256")}

    def census(self, scopes):
        indexed = {r["path"]: r for r in self.a.tracked(self.repo)}
        paths = sorted(set(indexed) | set(self.a.untracked(self.repo)))
        selected = [p for p in paths if any(p == s or p.startswith(s + "/") for s in scopes)]
        if len(selected) > MAX_FILES:
            self.fail("SCOPED_FILE_LIMIT_EXCEEDED")
        rows, blobs, total, excluded = [], {}, 0, []
        folded = set()
        for path in selected:
            self.path(path)
            if path.casefold() in folded:
                self.fail("CASE_ALIAS_UNSUPPORTED")
            folded.add(path.casefold())
            # Conservative filename screen, not a claim of secret detection.
            names = [p.lower() for p in Path(path).parts]
            if any(n.startswith(".env") or n in {".ssh", "credentials", "credentials.json", "secrets.json"}
                   or n.endswith((".pem", ".key", ".pfx", ".p12")) for n in names):
                excluded.append({"path": path, "reason": "SENSITIVE_NAME"})
                continue
            old = indexed.get(path)
            if old and old["mode"] not in ("100644", "100755"):
                self.fail("UNSUPPORTED_INDEX_MODE: " + path)
            full = self.source(path)
            present = full.exists()
            data = self.read_bytes(full, MAX_FILE) if present else None
            if data is not None:
                total += len(data)
                if total > MAX_TOTAL:
                    self.fail("SCOPED_BYTE_LIMIT_EXCEEDED")
                blobs[self.a.hash_bytes(data)] = data
            rows.append({"path": path, "sha256": self.a.hash_bytes(data) if data is not None else None,
                         "bytes": len(data) if data is not None else 0, "present": present,
                         "mode": self.a.effective_worktree_mode(full, old["mode"] if old else None),
                         "index_mode": old["mode"] if old else None,
                         "index_oid": old["index_oid"] if old else None})
        return rows, blobs, excluded

    def capture(self, scopes, allow_empty=False):
        scopes = sorted(set(self.path(s.rstrip("/")) for s in scopes))
        if not scopes:
            self.fail("EXPLICIT_SCOPES_REQUIRED")
        before = self.metadata()
        rows, blobs, excluded = self.census(scopes)
        if not allow_empty and any(not any(r["path"] == s or r["path"].startswith(s + "/")
                                          for r in rows) for s in scopes):
            self.fail("EMPTY_OR_EXCLUDED_SCOPE")
        rows2, _, excluded2 = self.census(scopes)
        if rows != rows2 or excluded != excluded2 or before != self.metadata():
            self.fail("SOURCE_CHANGED_DURING_CAPTURE", "STALE")
        if not rows and not allow_empty:
            self.fail("ZERO_SELECTED_INPUTS")
        self.capacity(sum(map(len, blobs.values())) + MAX_RECORD)
        for data in blobs.values():
            self.put("blobs", data)
        payload = {"producer": self.producer, "scope": scopes, "metadata": before, "files": rows,
                   "excluded": excluded, "ignored_policy": "Git-ignored untracked inputs omitted",
                   "claim": "SCOPED_BYTES_ONLY_NOT_INSPECTION_OR_APPROVAL"}
        identity = self.record("snapshots", payload)
        final_rows, _, final_excluded = self.census(scopes)
        if final_rows != rows or final_excluded != excluded or before != self.metadata():
            self.fail("SOURCE_CHANGED_DURING_PUBLICATION", "STALE")
        return identity, {"state": "PASSED", "snapshot": identity, "file_count": len(rows),
                          "scope": scopes, "excluded": excluded, "metadata": before,
                          "claim": payload["claim"]}

    def files(self, snap):
        rows = snap["files"]
        if len(rows) > MAX_FILES:
            self.fail("INVALID_SNAPSHOT")
        result = {}
        for row in rows:
            path = self.path(row["path"])
            if path in result:
                self.fail("DUPLICATE_SNAPSHOT_PATH")
            if row["present"]:
                data = self.blob(row["sha256"])
                if len(data) != row["bytes"]:
                    self.fail("SNAPSHOT_BYTE_COUNT_MISMATCH")
            result[path] = row
        return result

    def lines(self, row):
        if not row or not row["present"]:
            return []
        raw = self.blob(row["sha256"])
        if b"\0" in raw:
            return None
        try:
            return raw.decode("utf-8").splitlines(keepends=True)
        except UnicodeDecodeError:
            return None

    def hunks(self, old, new):
        left, right = self.lines(old), self.lines(new)
        if left is None or right is None:
            return {"kind": "BINARY", "hunks": []}
        if len(left) * len(right) > MAX_DIFF_PRODUCT or max(len(left), len(right)) > 20000:
            return {"kind": "RANGE_ONLY_DIFF_LIMIT", "hunks": []}
        groups = list(difflib.SequenceMatcher(None, left, right, autojunk=False).get_grouped_opcodes(3))
        rows = []
        for group in groups:
            span = {"old": [group[0][1], group[-1][2]], "new": [group[0][3], group[-1][4]]}
            h = self.digest({"old_sha256": old and old["sha256"], "new_sha256": new and new["sha256"],
                             "span": span, "opcodes": group})
            rows.append({"id": h, **span})
        return {"kind": "TEXT", "hunks": rows}

    def delta(self, baseline, offset=0, limit=20):
        if offset < 0 or not 1 <= limit <= 100:
            self.fail("INVALID_PAGE")
        previous = self.load("snapshots", baseline)
        old = self.files(previous)  # Missing dirty preimages never fall back to HEAD.
        current_id, _ = self.capture(previous["scope"], allow_empty=True)
        current = self.load("snapshots", current_id)
        new = self.files(current)
        changes = []
        for path in sorted(set(old) | set(new)):
            a, b = old.get(path), new.get(path)
            if a == b:
                continue
            effective = lambda r: (r["sha256"], r["mode"], r["present"]) if r else (None, None, False)
            kind = "A" if not a or not a["present"] else "D" if not b or not b["present"] else "M"
            if effective(a) == effective(b):
                kind = "GIT_METADATA_ONLY"
            diff = self.hunks(a, b) if kind != "GIT_METADATA_ONLY" else {"kind": "METADATA", "hunks": []}
            changes.append({"path": path, "change": kind, "old": a, "new": b, **diff})
        identity = self.record("deltas", {"baseline": baseline, "current": current_id, "changes": changes})
        if offset < 0 or not 1 <= limit <= 100:
            self.fail("INVALID_PAGE")
        compact = []
        for row in changes[offset:offset + limit]:
            compact.append({**row, "hunks": row["hunks"][:20], "hunk_count": len(row["hunks"]),
                            "hunks_truncated": len(row["hunks"]) > 20})
        return {"state": "PASSED", "delta": identity, "baseline": baseline, "current": current_id,
                "producer_changed": previous["producer"] != current["producer"],
                "metadata_changed": previous["metadata"] != current["metadata"],
                "old_metadata": previous["metadata"], "new_metadata": current["metadata"],
                "changes": compact, "total_changes": len(changes),
                "next_offset": offset + limit if offset + limit < len(changes) else None,
                "excluded": current["excluded"], "claim": "ROUTING_ONLY_NO_DEPENDENCY_CLOSURE"}

    def current_row(self, row, path):
        full = self.source(path)
        if row is None or not row["present"]:
            if full.exists():
                self.fail("STALE_CURRENT_FILE", "STALE")
            return
        if not full.exists():
            self.fail("STALE_CURRENT_FILE", "STALE")
        raw = self.read_bytes(full, MAX_FILE)
        indexed_mode = next((r["mode"] for r in self.a.tracked(self.repo) if r["path"] == path), None)
        if self.a.hash_bytes(raw) != row["sha256"] or self.a.effective_worktree_mode(full, indexed_mode) != row["mode"]:
            self.fail("STALE_CURRENT_FILE", "STALE")

    def show(self, snapshot_id, delta_id, path, start, end, hunk, task):
        path = self.path(path)
        if bool(snapshot_id) == bool(delta_id):
            self.fail("EXACTLY_ONE_SNAPSHOT_OR_DELTA_REQUIRED")
        if delta_id:
            delta = self.load("deltas", delta_id)
            old_snap = self.load("snapshots", delta["baseline"])
            snap = self.load("snapshots", delta["current"])
            old, new = self.files(old_snap).get(path), self.files(snap).get(path)
            snapshot_id = delta["current"]
        else:
            snap = self.load("snapshots", snapshot_id)
            old, new = None, self.files(snap).get(path)
        if new is None and old is None:
            self.fail("PATH_NOT_IN_SNAPSHOT")
        self.current_row(new, path)
        segments = []
        if hunk:
            if not delta_id or start is not None or end is not None:
                self.fail("HUNK_REQUIRES_DELTA_WITHOUT_LINE_RANGE")
            match = next((r for r in self.hunks(old, new)["hunks"] if r["id"] == hunk), None)
            if match is None:
                self.fail("UNKNOWN_HUNK")
            for side, row in (("old", old), ("new", new)):
                lo, hi = match[side]
                lines = self.lines(row)
                segments.append({"side": side, "sha256": row and row["sha256"],
                                 "start": lo + 1, "end": hi, "text": "".join(lines[lo:hi])})
        else:
            lines = self.lines(new)
            if lines is None:
                self.fail("BINARY_CONTENT_NOT_DISPLAYED")
            if start is None or end is None or start < 1 or end < start or end > len(lines):
                self.fail("EXPLICIT_VALID_LINE_RANGE_REQUIRED")
            segments.append({"side": "new", "sha256": new["sha256"], "start": start, "end": end,
                             "text": "".join(lines[start - 1:end])})
        if sum(len(s["text"].encode()) for s in segments) > MAX_OUTPUT:
            self.fail("DISPLAY_LIMIT_EXCEEDED; request a smaller range")
        self.current_row(new, path)
        if not task or len(task) > 200:
            self.fail("BOUNDED_TASK_LABEL_REQUIRED")
        payload = {"snapshot": snapshot_id, "delta": delta_id, "path": path, "task": task,
                   "segments": [{k: v for k, v in s.items() if k != "text"} for s in segments],
                   "display_sha256": self.digest(segments), "producer": self.producer,
                   "claim": "PREPARED_FOR_DISPLAY_NOT_UNDERSTANDING_REVIEW_OR_APPROVAL"}
        self.capacity(MAX_RECORD)
        receipt = self.record("receipts", payload)
        return {"state": "PASSED", "receipt": receipt, **payload, "segments": segments}

    def receipt(self, identity):
        result = self.load("receipts", identity)
        snap = self.load("snapshots", result["snapshot"])
        row = self.files(snap).get(result["path"])
        try:
            self.current_row(row, result["path"])
            state = "CURRENT_BYTES_ONLY"
        except self.a.ToolError as exc:
            if exc.state != "STALE":
                raise
            state = "STALE_BYTES"
        return {"state": "PASSED", "receipt": identity, "receipt_record": result,
                "byte_status": state, "conclusion_status": "NOT_ESTABLISHED",
                "dependency_status": "NOT_CHECKED"}


def dispatch(api, args):
    lock = None
    try:
        cache = Cache(api, args.repo, args.cache_dir)
        if getattr(args, "json", None) is not None:
            output = args.json.absolute()
            cache.no_links(output)
            # Global JSON output must not bypass the cache command's external-
            # artifacts boundary or overwrite content-addressed cache objects.
            Cache(api, args.repo, output.parent)
            if output.resolve() == cache.root or cache.root in output.resolve().parents:
                cache.fail("REPORT_MUST_BE_OUTSIDE_MANAGED_CACHE")
        if args.context_command != "receipt":
            lock = cache.lock()
        if args.context_command == "snapshot":
            return cache.capture(args.scope)[1]
        if args.context_command == "delta":
            return cache.delta(args.baseline, args.offset, args.limit)
        if args.context_command == "show":
            return cache.show(args.snapshot, args.delta, args.path, args.start, args.end, args.hunk, args.task)
        if args.context_command == "receipt":
            return cache.receipt(args.receipt_id)
        cache.fail("UNKNOWN_CONTEXT_COMMAND")
    except (OSError, ValueError, KeyError, TypeError, AttributeError, RecursionError, OverflowError) as exc:
        raise api.ToolError("BLOCKED", "INVALID_OR_UNAVAILABLE_CONTEXT_CACHE: " + type(exc).__name__) from exc
    finally:
        if lock is not None:
            lock.unlink(missing_ok=True)
