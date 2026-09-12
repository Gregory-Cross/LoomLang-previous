from __future__ import annotations

import contextlib
import hashlib
import importlib.util
import io
import json
from pathlib import Path
import tempfile
import unittest
TOOL = Path(__file__).resolve().parents[1] / "delegation_metrics.py"
SPEC = importlib.util.spec_from_file_location("delegation_metrics", TOOL)
dm = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
SPEC.loader.exec_module(dm)

SCHEMA = "loom.delegation-observation.v2"
RUBRIC = "loom.subjective.v2-1-7"
HASH_A = "a" * 64
HASH_B = "b" * 64
class DelegationMetricsTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.serial = 0
        evidence = self.root / "delivered.txt"
        evidence.write_text("delivered evidence", encoding="utf-8")
        self.evidence = self.ref(evidence)

    def write(self, value, *, raw=False):
        self.serial += 1
        path = self.root / f"fixture-{self.serial}.json"
        data = value if raw else json.dumps(value)
        path.write_text(data, encoding="utf-8", newline="\n")
        return path

    def ref(self, path, *, sha256=None, origin=None):
        result = {
            "path": str(path.resolve()),
            "sha256": sha256 or hashlib.sha256(path.read_bytes()).hexdigest(),
        }
        if origin:
            result["origin"] = origin
        return result

    def event(self, kind, eid, attempt="attempt-1", **extra):
        result = {
            "schema_version": SCHEMA,
            "event": kind,
            "event_id": eid,
            "attempt_id": attempt,
            "subject_kind": "subagent",
            "recorded_at": "2026-09-10T12:00:00+00:00",
            "retrospective": False,
            "policy_version": "test-policy",
            "task_family": "tests",
            "task_summary": "Synthetic delegation regression.",
            "parent_task": "parent",
            "agent_task": "bounded child task",
            "task_input_refs": [],
            "requested_model": "gpt-test",
            "requested_effort": "high",
            "confirmed_model": None,
            "confirmed_effort": None,
            "confirmation_source": None,
            "selection": {
                "goal": "quality", "difficulty": "medium", "risk": "medium",
                "scope": "tests", "reason": "exercise the contract",
                "alternatives_considered": [],
            },
            "outcome": "pending" if kind == "selection" else "complete",
            "measurements": None,
            "assessment": None,
            "evidence_refs": [],
            "limitations": [],
        }
        result.update(extra)
        return result

    def assessment(self, eid="assessment-1", attempt="attempt-1", **extra):
        fields = {
            "delivery_id": f"delivery-{eid}",
            "delivered_subject": self.evidence,
            "evidence_refs": [self.evidence],
            "verification": {
                "task_instance_id": attempt, "role": "implementation",
                "delivery_stage": "first_delivery", "checked_scope": ["fixture"],
                "unchecked_scope": [],
            },
            "assessment": {
                "rubric_version": RUBRIC, "grader": "primary", "kind": "subjective",
                "confidence": "high", "rework": "none",
                "rationale": "Synthetic evidence supports the assigned assertion.",
                "verification_performed": "Inspected the synthetic fixture.",
                "correctness": 4, "assigned_scope_coverage": None,
                "usability": None, "scope_discipline": None,
            },
        }
        fields.update(extra)
        return self.event("assessment", eid, attempt, **fields)

    def regrade(self, eid, target, score=4, attempt="attempt-1"):
        original = self.assessment(attempt=attempt)
        return self.event(
            "correction", eid, attempt, supersedes_event_id=target,
            delivery_id=original["delivery_id"], delivered_subject=self.evidence,
            evidence_refs=[self.evidence], verification=original["verification"],
            assessment=dict(original["assessment"], correctness=score),
        )

    def analyze(self, events, *, origin="shared-log"):
        path = self.write(events)
        return dm.analyze([self.ref(path, origin=origin)])

    def card(self, checks, judgments=None):
        return {
            "schema": "loom.delegation-scorecard.v1",
            "attempt_id": "attempt-1",
            "role": "finish",
            "delivery_stage": "draft",
            "scope": "tests",
            "planned_before_work": True,
            "checks": checks,
            "judgments": judgments or [],
        }

    def test_strict_json_rejects_duplicate_keys(self):
        self.assertEqual(dm.strict_json(b"\xef\xbb\xbf{\"x\": 1}"), {"x": 1})
        with self.assertRaisesRegex(ValueError, "duplicate JSON key: x"):
            dm.strict_json('{"x": 1, "x": 2}')

    def test_strict_json_rejects_nonfinite_numbers(self):
        for token in ("NaN", "Infinity", "-Infinity", "1e9999"):
            with self.subTest(token=token), self.assertRaisesRegex(ValueError, "nonfinite"):
                dm.strict_json(f'{{"x": {token}}}')

    def test_exact_bound_event_timestamp_is_not_ignored(self):
        first = self.assessment("same")
        second = dict(first, recorded_at="2026-09-10T12:00:01+00:00")
        result = self.analyze([first, second])
        self.assertEqual(result["raw_rows"], 2)
        self.assertIn("conflicting event ID: same", result["issues"])

    def test_legacy_timestamp_only_replay_is_still_deduplicated(self):
        first = dict(self.event('selection', 'same'), schema_version=dm.V1)
        second = dict(first, recorded_at='2026-09-10T12:00:01+00:00')
        result = self.analyze([first, second])
        self.assertEqual(result['issues'], [])
        self.assertEqual(result['duplicate_rows_ignoring_recorded_at'], 1)

    def test_conflicting_event_id_excludes_attempt(self):
        first = self.event("selection", "same", selection={"risk": "low"})
        second = self.event("selection", "same", selection={"risk": "high"})
        result = self.analyze([first, second])
        self.assertEqual(result["excluded_attempts"], ["attempt-1"])
        self.assertIn("conflicting event ID: same", result["issues"])

    def test_correction_chain_uses_only_effective_tail(self):
        selection = self.event("selection", "selection-1")
        original = self.assessment(
            assessment=dict(self.assessment()["assessment"], correctness=1))
        correction = self.event(
            "correction", "correction-1", supersedes_event_id="assessment-1",
            delivery_id=original["delivery_id"], delivered_subject=self.evidence,
            evidence_refs=[self.evidence], verification=original["verification"],
            assessment=dict(original["assessment"], correctness=3),
        )
        tail = dict(correction, event_id="correction-2", supersedes_event_id="correction-1",
                    assessment=dict(original["assessment"], correctness=4))
        result = self.analyze([selection, original, correction, tail])
        self.assertEqual((result["correction_events"], result["superseded_events"]), (2, 2))
        self.assertEqual(result["assessed_summary"]["grades"]["correctness"]["distribution"], {4: 1})

    def test_orphan_correction_is_excluded(self):
        orphan = self.event("correction", "correction-1", supersedes_event_id="missing")
        result = self.analyze([orphan])
        self.assertIn("missing correction target: missing", result["issues"])
        self.assertEqual(result["excluded_attempts"], ["attempt-1"])

    def test_branched_correction_is_excluded(self):
        original = self.assessment()
        left = self.regrade("left", "assessment-1")
        right = self.regrade("right", "assessment-1")
        result = self.analyze([original, left, right])
        self.assertIn("branched correction: assessment-1", result["issues"])
        self.assertEqual(result["assessed_summary"]["attempts"], 0)

    def test_correction_cycle_is_excluded(self):
        left = self.regrade("left", "right")
        right = self.regrade("right", "left")
        result = self.analyze([left, right])
        self.assertTrue(any(issue.startswith("correction cycle:") for issue in result["issues"]))
        self.assertEqual(result["excluded_attempts"], ["attempt-1"])

    def test_missing_scores_and_telemetry_remain_missing(self):
        selection = self.event("selection", "selection-1", requested_model=None, requested_effort=None)
        row = self.assessment(requested_model=None, requested_effort=None,
                              assessment=dict(self.assessment()["assessment"], correctness=None),
                              measurements={"elapsed_seconds": None})
        result = self.analyze([selection, row])
        correctness = result["assessed_summary"]["grades"]["correctness"]
        self.assertEqual((correctness["n"], correctness["missing"], correctness["central_grades"]),
                         (0, 1, None))
        self.assertEqual(result["assessed_summary"]["telemetry"]["elapsed_seconds"]["present"], 0)
        self.assertEqual(result["assessed_summary"]["confirmed_model_count"], 0)
        self.assertIn("UNKNOWN / UNKNOWN", result["by_requested_route"])

    def test_assessment_inherits_explicit_selection_metadata(self):
        selection = self.event(
            "selection", "selection-1", requested_model="gpt-selected",
            requested_effort="medium", task_family="selected-family",
            selection={"goal": "quality", "risk": "high", "difficulty": "high",
                       "scope": "tests", "reason": "selected route", "alternatives_considered": []})
        row = self.assessment(
            requested_model=None, requested_effort=None, task_family="selected-family",
            selection={"goal": "quality", "risk": "high", "difficulty": "high",
                       "scope": "tests", "reason": "selected route", "alternatives_considered": []})
        result = self.analyze([selection, row])
        self.assertIn("gpt-selected / medium", result["by_requested_route"])
        self.assertEqual(result["task_families"], {"selected-family": 1})
        self.assertEqual((result["assessed_summary"]["risk_present"],
                          result["assessed_summary"]["difficulty_present"]), (1, 1))

    def test_conflicting_selection_metadata_excludes_attempt(self):
        selection = self.event("selection", "selection-1", requested_model="gpt-first")
        row = self.assessment(requested_model="gpt-second")
        result = self.analyze([selection, row])
        self.assertEqual(result["excluded_attempts"], ["attempt-1"])
        self.assertEqual(result["assessed_summary"]["attempts"], 0)
        self.assertTrue(any("requested_model" in issue for issue in result["issues"]))

    def test_selection_correction_controls_attribution(self):
        original = self.event("selection", "selection-1", requested_model="old")
        correction = self.event("correction", "fixed", requested_model="new",
                                supersedes_event_id="selection-1")
        result = self.analyze([original, correction, self.assessment(requested_model=None)])
        self.assertIn("new / high", result["by_requested_route"])
        self.assertFalse(result["issues"])

    def test_conflicting_risk_is_not_silently_reconciled(self):
        selection = self.event("selection", "selection-1", selection={"risk": "high"})
        selection["selection"] = dict(self.event("selection", "template")["selection"], risk="high")
        row = self.assessment(selection=dict(selection["selection"], risk="low"))
        result = self.analyze([selection, row])
        self.assertEqual(result["excluded_attempts"], ["attempt-1"])
        self.assertIn("selection.risk", result["issues"][0])

    def test_explicit_legacy_aliases_are_counted(self):
        row = self.assessment(assessment={
            "rubric_version": dm.OLD_RUBRIC, "grader": "primary", "kind": "subjective",
            "confidence": "high", "rework": "none", "rationale": "legacy alias probe",
            "verification_performed": "fixture inspection", "coverage": 3,
            "usability_review_burden": 2,
        })
        row['schema_version'] = dm.V1
        result = self.analyze([row])
        self.assertEqual(result['issues'], [])
        grades = result['assessed_summary']['grades']
        self.assertEqual(grades['assigned_scope_coverage']['legacy_alias_values'], 1)
        self.assertEqual(grades['usability']['distribution'], {2: 1})

    def test_conflicting_legacy_alias_is_rejected(self):
        row = self.assessment(assessment=dict(
            self.assessment()["assessment"], assigned_scope_coverage=4, coverage=3))
        row['schema_version'] = dm.V1
        row['assessment']['rubric_version'] = dm.OLD_RUBRIC
        result = self.analyze([row])
        self.assertIn("conflicting legacy grade alias", json.dumps(result["record_validation_issues"]))

    def test_pinned_file_check_passes(self):
        artifact = self.write("evidence", raw=True)
        result = dm.score(self.card([{
            "id": "bytes", "method": "file_sha256", "required": True,
            "artifact": self.ref(artifact),
        }]))
        self.assertEqual(result["automatic_gate"], "PASS")

    def test_pinned_json_equality_passes(self):
        artifact = self.write({"outer": {"b": 2, "a": 1}})
        result = dm.score(self.card([{
            "id": "receipt", "method": "json_equal", "required": True,
            "artifact": self.ref(artifact), "query": ["outer"], "equals": {"a": 1, "b": 2},
        }]))
        self.assertEqual(result["automatic_checks"][0]["status"], "PASS")

    def test_json_query_uses_containers_not_python_scalar_indexing(self):
        artifact = self.write({"status": "PASS", "items": ["x"]})
        for query in (["status", 0], ["items", -1], ["items", True], ["items", "0"]):
            with self.subTest(query=query):
                result = dm.score(self.card([{
                    "id": "query", "method": "json_equal", "required": True,
                    "artifact": self.ref(artifact), "query": query, "equals": "P",
                }]))
                self.assertEqual(result["automatic_gate"], "BLOCKED")
        result = dm.score(self.card([{
            "id": "query", "method": "json_equal", "required": True,
            "artifact": self.ref(artifact), "query": ["items", 0], "equals": "x",
        }]))
        self.assertEqual(result["automatic_gate"], "PASS")

    def test_zero_checks_are_rejected(self):
        with self.assertRaisesRegex(ValueError, "at least one"):
            dm.score(self.card([]))

    def test_optional_only_checks_are_not_assessed(self):
        artifact = self.write({"value": 1})
        result = dm.score(self.card([{
            "id": "optional", "method": "json_equal", "required": False,
            "artifact": self.ref(artifact), "query": ["value"], "equals": 2,
        }]))
        self.assertEqual(result["automatic_gate"], "NOT_ASSESSED")
        self.assertEqual(result["automatic_counts"], {"FAIL": 1})

    def test_missing_evidence_blocks_required_check(self):
        missing = self.root / "missing.txt"
        result = dm.score(self.card([{
            "id": "missing", "method": "file_sha256", "required": True,
            "artifact": {"path": str(missing.resolve()), "sha256": HASH_A},
        }]))
        self.assertEqual(result["automatic_gate"], "BLOCKED")

    def test_stale_evidence_blocks_required_check(self):
        artifact = self.write("before", raw=True)
        stale = self.ref(artifact)
        artifact.write_text("after", encoding="utf-8")
        result = dm.score(self.card([{
            "id": "stale", "method": "file_sha256", "required": True, "artifact": stale,
        }]))
        self.assertEqual(result["automatic_checks"][0]["status"], "BLOCKED")

    def scope_check(self, before, after, allowed):
        before_path = self.write({"root": "R", "scope": "owned", "files": before})
        after_path = self.write({"root": "R", "scope": "owned", "files": after})
        return {
            "id": "scope", "method": "snapshot_scope", "required": True,
            "before": self.ref(before_path), "after": self.ref(after_path),
            "allowed_paths": allowed,
        }

    def test_scope_diff_allows_named_add_and_delete(self):
        check = self.scope_check({"keep": HASH_A, "delete": HASH_A},
                                 {"keep": HASH_A, "add": HASH_B}, ["add", "delete"])
        result = dm.score(self.card([check]))
        self.assertEqual(result["automatic_gate"], "PASS")
        self.assertEqual(result["automatic_checks"][0]["detail"]["changed_paths"], ["add", "delete"])

    def test_scope_diff_fails_for_outside_change(self):
        check = self.scope_check({"inside": HASH_A, "outside": HASH_A},
                                 {"inside": HASH_B, "outside": HASH_B}, ["inside"])
        result = dm.score(self.card([check]))
        self.assertEqual(result["automatic_gate"], "FAIL")
        self.assertEqual(result["automatic_checks"][0]["detail"]["outside_allowed"], ["outside"])

    def test_scope_snapshot_mismatch_blocks(self):
        check = self.scope_check({"file": HASH_A}, {"file": HASH_B}, ["file"])
        Path(check["before"]["path"]).write_text("stale", encoding="utf-8")
        result = dm.score(self.card([check]))
        self.assertEqual(result["automatic_gate"], "BLOCKED")

    def test_attributed_judgment_is_preserved_without_scoring(self):
        artifact = self.write("evidence", raw=True)
        judgment = {
            "id": "review", "status": "PASS", "grader_kind": "other_agent",
            "criterion": "Focused review", "rationale": "No defect found.",
            "evidence_refs": [self.ref(artifact)],
        }
        result = dm.score(self.card([{
            "id": "bytes", "method": "file_sha256", "required": True,
            "artifact": self.ref(artifact),
        }], [judgment]))
        self.assertEqual(result["recorded_judgments"], [judgment])
        self.assertIsNone(result["overall_quality_score"])
        self.assertFalse(result["independence_verified"])

    def test_judgment_without_attribution_evidence_is_rejected(self):
        judgment = {
            "id": "review", "status": "PASS", "grader_kind": "not_assigned",
            "criterion": "Focused review", "rationale": "Claim only.", "evidence_refs": [],
        }
        artifact = self.write("evidence", raw=True)
        with self.assertRaisesRegex(ValueError, "lacks attribution/evidence"):
            dm.score(self.card([{
                "id": "bytes", "method": "file_sha256", "required": True,
                "artifact": self.ref(artifact),
            }], [judgment]))

    def test_cli_never_overwrites_existing_output(self):
        artifact = self.write("evidence", raw=True)
        card_path = self.write(self.card([{
            "id": "bytes", "method": "file_sha256", "required": True,
            "artifact": self.ref(artifact),
        }]))
        output = self.root / "result.json"
        output.write_text("preserve me", encoding="utf-8")
        stderr = io.StringIO()
        with contextlib.redirect_stderr(stderr):
            status = dm.main(["score", str(card_path), "--out", str(output)])
        self.assertEqual(status, 2)
        self.assertEqual(output.read_text(encoding="utf-8"), "preserve me")
        self.assertEqual(json.loads(stderr.getvalue())["status"], "REJECTED")


if __name__ == "__main__":
    unittest.main()
