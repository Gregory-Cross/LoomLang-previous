"""Portable controls for receipt predicates; no compiler or historical ZIP needed."""
import ast
import copy
import contextlib
import io
import json
from pathlib import Path
import subprocess
import tempfile
import unittest

from tools import verify_loom_ei26_receipt as v


class ReceiptControls(unittest.TestCase):
    def test_required_milestone_and_duplicate_record(self):
        row = {"name": "required", "value": 7, "outcome": "prepared"}
        raw = (b"EI25_CORPUS name=required outcome=prepared trace=Trace { "
               b"computed: Some(7), authorizer_operand: Some(7), checked: true, "
               b"protected_entered: true, frozen_inputs_derived: true, "
               b"frozen_inputs_validated: true, prospective_derived: true }\n")
        self.assertTrue(v.validate_observations(raw, [row])[0]["all_three_actual_boundary_flags"])
        for bad in [raw.replace(b"prospective_derived: true", b"prospective_derived: false"), raw + raw]:
            with self.assertRaises(v.ReceiptFailure):
                v.validate_observations(bad, [row])

    def test_source_delta_and_preservation(self):
        def snapshot(files):
            return {"files": files, "source_sha256": v.sha(json.dumps(files, sort_keys=True, separators=(",", ":")).encode()),
                    "head": "a" * 40, "index_sha256": "b" * 64}
        before = snapshot({"a.rs": "1" * 64, "b.rs": "2" * 64})
        final = snapshot({"a.rs": "3" * 64, "b.rs": "2" * 64})
        delta = [{"path": "a.rs", "before_sha256": "1" * 64, "after_sha256": "3" * 64}]
        self.assertEqual(v.validate_delta(before, final, delta), ["a.rs"])
        changed = snapshot({"a.rs": "3" * 64, "b.rs": "4" * 64})
        with self.assertRaises(v.ReceiptFailure):
            v.validate_delta(before, changed, delta)
        changed = copy.deepcopy(final)
        changed["index_sha256"] = "c" * 64
        with self.assertRaises(v.ReceiptFailure):
            v.validate_delta(before, changed, delta)

    def test_invalid_output_scope_never_writes(self):
        with tempfile.TemporaryDirectory(prefix="loom-receipt-") as raw:
            root = Path(raw)
            repo, evidence = root / "repo", root / "evidence"
            repo.mkdir(); evidence.mkdir()
            for target in [repo / "new.json", evidence / "new.json", root / "missing" / "new.json"]:
                with contextlib.redirect_stdout(io.StringIO()):
                    result = v.main(["--repo", str(repo), "--evidence", str(evidence),
                                     "--subject", str(root / "absent.json"),
                                     "--expected-subject-sha256", "0" * 64, "--output", str(target)])
                self.assertEqual(result, 1)
                self.assertFalse(target.exists())

    def test_exclusive_output_preserves_existing_bytes(self):
        with tempfile.TemporaryDirectory(prefix="loom-receipt-") as raw:
            target = Path(raw) / "receipt.json"
            v.write_new_json(target, {"sentinel": 1})
            before = target.read_bytes()
            with self.assertRaises(FileExistsError):
                v.write_new_json(target, {"status": "FAIL"})
            self.assertEqual(target.read_bytes(), before)

    def test_explicit_whitespace_link_and_json_failures(self):
        with self.assertRaises(v.ReceiptFailure):
            v.validate_whitespace(Path.cwd(), ["a.rs"],
                lambda *args, **kwargs: subprocess.CompletedProcess(args, 2, b"", b"bad"))
        with tempfile.TemporaryDirectory(prefix="loom-receipt-") as raw:
            root = Path(raw)
            (root / "doc.md").write_text("[missing](missing.md)", encoding="utf-8")
            with self.assertRaises(v.ReceiptFailure):
                v.validate_links(root, ["doc.md"])
        with self.assertRaises(v.ReceiptFailure):
            v.load_bytes(b'{"status":"PASS","status":"FAIL"}', "duplicate")

    def test_acceptance_predicates_have_no_python_assert(self):
        tree = ast.parse(Path(v.__file__).read_text(encoding="utf-8"))
        self.assertFalse(any(isinstance(node, ast.Assert) for node in ast.walk(tree)))


if __name__ == "__main__":
    unittest.main()
