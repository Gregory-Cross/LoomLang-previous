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
SPEC = importlib.util.spec_from_file_location("delegation_metrics_review", TOOL)
dm = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
SPEC.loader.exec_module(dm)

V1 = "loom.delegation-observation.v1"
V2 = "loom.delegation-observation.v2"
OLD = "loom.subjective.v1-0-4"
NEW = "loom.subjective.v2-1-7"


class DelegationReviewRegressionTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.serial = 0
        self.first_subject = self.make_ref("first-delivery.txt", "first delivery")
        self.repaired_subject = self.make_ref("repaired-delivery.txt", "repaired delivery")

    def make_ref(self, name, text):
        path = self.root / name
        path.write_text(text, encoding="utf-8", newline="\n")
        return self.ref(path)

    @staticmethod
    def ref(path, *, origin=None):
        result = {"path": str(path.resolve()), "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}
        if origin is not None:
            result["origin"] = origin
        return result

    def common(self, kind, eid, attempt, *, schema=V2, outcome=None):
        result = {
            "schema_version": schema,
            "event": kind,
            "event_id": eid,
            "attempt_id": attempt,
            "recorded_at": "2026-09-10T12:00:00+00:00",
            "retrospective": False,
            "policy_version": "synthetic-policy",
            "task_family": "regression",
            "task_summary": "Synthetic analyzer regression.",
            "parent_task": "parent-task",
            "agent_task": "bounded delegated task",
            "task_input_refs": [],
            "requested_model": "gpt-test",
            "requested_effort": "high",
            "confirmed_model": None,
            "confirmed_effort": None,
            "confirmation_source": None,
            "selection": {
                "goal": "quality",
                "difficulty": "medium",
                "risk": "medium",
                "scope": "synthetic analyzer behavior",
                "reason": "exercise a documented invariant",
                "alternatives_considered": [],
            },
            "outcome": outcome or ("pending" if kind == "selection" else "complete"),
            "measurements": None,
            "assessment": None,
            "evidence_refs": [],
            "limitations": [],
        }
        if schema == V2:
            result["subject_kind"] = "subagent"
        return result

    def selection(self, eid, attempt, *, outcome="pending", schema=V2):
        return self.common("selection", eid, attempt, schema=schema, outcome=outcome)

    def assessment(self, eid, attempt, score, *, delivery_id=None, subject=None,
                   prior=None, stage="first_delivery", schema=V2, outcome="complete"):
        result = self.common("assessment", eid, attempt, schema=schema, outcome=outcome)
        result["assessment"] = {
            "rubric_version": NEW if schema == V2 else OLD,
            "grader": "primary",
            "kind": "subjective",
            "confidence": "high",
            "rework": "none",
            "rationale": "The fixture gives direct evidence for this synthetic grade.",
            "verification_performed": "Inspected the complete synthetic fixture.",
            "correctness": score,
            "assigned_scope_coverage": score,
            "usability": score,
            "scope_discipline": score,
        }
        result["evidence_refs"] = [subject or self.first_subject]
        if schema == V2:
            result["delivery_id"] = delivery_id or f"delivery-{eid}"
            result["delivered_subject"] = subject or self.first_subject
            if prior is not None:
                result["prior_delivery_id"] = prior
            result["verification"] = {
                "task_instance_id": attempt,
                "role": "implementation",
                "delivery_stage": stage,
                "checked_scope": ["complete synthetic fixture"],
                "unchecked_scope": [],
            }
        return result

    def regrade(self, eid, target, attempt, score, *, delivery_id="delivery-one",
                subject=None, prior=None, stage="first_delivery"):
        result = self.assessment(eid, attempt, score, delivery_id=delivery_id,
                                 subject=subject or self.first_subject, prior=prior, stage=stage)
        result["event"] = "correction"
        result["supersedes_event_id"] = target
        return result

    def analyze(self, events, *, allow_legacy_v2=False, origin="shared-log"):
        self.serial += 1
        path = self.root / f"events-{self.serial}.json"
        path.write_text(json.dumps(events), encoding="utf-8", newline="\n")
        return dm.analyze([self.ref(path, origin=origin)], allow_legacy_v2=allow_legacy_v2)

    def write_input_list(self, refs):
        self.serial += 1
        path = self.root / f"inputs-{self.serial}.json"
        path.write_text(json.dumps(refs), encoding="utf-8", newline="\n")
        return path

    def test_same_delivery_regrade_and_repaired_delivery_remain_distinct(self):
        selection = self.selection("selection", "attempt")
        original = self.assessment("first-grade", "attempt", 3, delivery_id="delivery-one")
        corrected = self.regrade("first-regrade", "first-grade", "attempt", 4)
        repaired = self.assessment(
            "repaired-grade", "attempt", 6, delivery_id="delivery-two",
            subject=self.repaired_subject, prior="delivery-one", stage="revised_final")

        result = self.analyze([selection, original, corrected, repaired])

        self.assertEqual(result["schema"], "loom.delegation-analysis.v3")
        self.assertEqual(result["attempt_summary"]["recorded_attempts"], 1)
        self.assertEqual((result["assessed_summary"]["attempts"],
                          result["assessed_summary"]["assessed_deliveries"]), (1, 2))
        self.assertEqual(result["assessed_summary"]["grades"]["correctness"]["distribution"],
                         {4: 1, 6: 1})
        effective = {item["delivery_id"]: item for item in result["effective_assessments"]}
        self.assertEqual(set(effective), {"delivery-one", "delivery-two"})
        self.assertEqual(effective["delivery-two"]["prior_delivery_id"], "delivery-one")
        self.assertEqual(effective["delivery-two"]["delivery_stage"], "revised_final")
        self.assertEqual(result["reassessed_attempts"][0]["current_event_id"], "first-regrade")

    def test_assessment_correction_cannot_change_subject_or_stage(self):
        original = self.assessment("grade", "attempt", 3, delivery_id="delivery-one")
        cases = {
            "subject": self.regrade("fix", "grade", "attempt", 4,
                                    subject=self.repaired_subject),
            "stage": self.regrade("fix", "grade", "attempt", 4, stage="revised_final"),
        }
        for label, correction in cases.items():
            with self.subTest(label=label):
                result = self.analyze([original, correction])
                self.assertEqual(result["attempt_summary"]["quarantined_attempts"], 1)
                self.assertIn("assessment correction changed delivery", "\n".join(result["issues"]))

    def test_identifiable_malformed_metadata_is_quarantined(self):
        malformed = self.selection("bad-selection", "attempt")
        malformed["selection"] = ["not", "an", "object"]

        result = self.analyze([malformed])

        self.assertEqual(result["attempt_summary"]["quarantined_attempts"], 1)
        self.assertEqual(result["quarantined_event_ids"], ["bad-selection"])
        self.assertIn("selection must be object or null", json.dumps(result["record_validation_issues"]))

    def test_reviewers_invalid_v2_fields_are_individually_rejected(self):
        cases = [
            ('outcome', lambda e: e.update(outcome='NOT_A_VALID_OUTCOME')),
            ('date', lambda e: e.update(recorded_at='not-a-date')),
            ('timezone', lambda e: e.update(recorded_at='2026-09-10T12:00:00')),
            ('bool', lambda e: e.update(retrospective='true')),
            ('attribution', lambda e: e['assessment'].pop('grader')),
            ('rationale', lambda e: e['assessment'].pop('rationale')),
            ('verification', lambda e: e.pop('verification')),
            ('evidence', lambda e: e.update(evidence_refs=[])),
            ('negative_time', lambda e: e.update(measurements={'elapsed_seconds': -20})),
            ('token_string', lambda e: e.update(measurements={'input_tokens': '20'})),
            ('token_bool', lambda e: e.update(measurements={'input_tokens': True})),
            ('cost_bool', lambda e: e.update(measurements={'monetary_cost': True})),
            ('no_currency', lambda e: e.update(measurements={'monetary_cost': 1})),
            ('source_list', lambda e: e.update(measurements={'telemetry_source': ['claimed']})),
            ('duration_bool', lambda e: e.update(measurements={'durations': [{'interval': 'verification', 'seconds': True, 'source': 'clock'}]})),
            ('null_alias', lambda e: e['assessment'].update(coverage=None)),
        ]
        neighbor = self.assessment('valid', 'neighbor', 5)
        for label, mutate in cases:
            bad = self.assessment('bad', 'bad-attempt', 7)
            mutate(bad)
            with self.subTest(label=label):
                result = self.analyze([bad, neighbor])
                self.assertIn('bad', result['quarantined_event_ids'])
                self.assertTrue(result['record_validation_issues'])
                self.assertEqual(result['assessed_summary']['grades']['correctness']['distribution'], {5: 1})

    def test_measurement_and_grade_limit_channels_remain_distinct(self):
        event = self.assessment('grade', 'attempt', 4)
        event['assessment']['grade_limit_reasons'] = {'correctness': ['verification_limited']}
        event['measurements'] = dict(elapsed_seconds=1.5, elapsed_interval='dispatch_to_observed_result',
                                    input_tokens=20, monetary_cost=0.02, currency='USD', telemetry_source='declared receipt',
                                    durations=[dict(interval='verification', seconds=0.3, source='observed clock')])
        result = self.analyze([event])
        self.assertEqual(result['issues'], [])
        summary = result['assessed_summary']
        self.assertEqual(summary['telemetry']['input_tokens'], dict(present=1, structurally_valid=1, source_declared=1, source_checked=0, missing=0))
        self.assertEqual(summary['grade_limit_reasons']['correctness'], {'verification_limited': 1})
        self.assertEqual(summary['named_durations']['by_interval'], {'verification': 1, 'dispatch_to_observed_result': 1})
        self.assertEqual(summary['named_durations']['source_checked'], 0)

    def test_invalid_historical_grade_is_reported_but_valid_correction_is_effective(self):
        invalid = self.assessment("grade", "attempt", 99, delivery_id="delivery-one")
        corrected = self.regrade("fix", "grade", "attempt", 5)

        result = self.analyze([invalid, corrected])

        self.assertIn("grade", result["quarantined_event_ids"])
        self.assertTrue(result["record_validation_issues"])
        self.assertEqual(result["assessed_summary"]["grades"]["correctness"]["distribution"], {5: 1})
        history = result["reassessed_attempts"][0]
        self.assertEqual(history["original_validation_status"], "INVALID")
        self.assertIsNone(history["original_assessment"])
        self.assertEqual(history["current_assessment"]["correctness"], 5)

    def test_explicit_primary_subject_is_rejected_in_v1_and_v2(self):
        for schema in (V1, V2):
            event = self.assessment("grade", "attempt", 4, schema=schema)
            event["subject_kind"] = "primary"
            with self.subTest(schema=schema), self.assertRaisesRegex(ValueError, "subagent-only"):
                self.analyze([event])

    def test_legacy_v2_requires_explicit_opt_in_and_stays_unbound(self):
        event = self.assessment("legacy", "attempt", 4)
        for field in ("subject_kind", "delivery_id", "delivered_subject"):
            event.pop(field)

        strict = self.analyze([event])
        self.assertEqual(strict["attempt_summary"]["quarantined_attempts"], 1)
        compatible = self.analyze([event], allow_legacy_v2=True)
        self.assertEqual(compatible["compatibility"]["policy"], "legacy-v2-unbound-2026-09-10")
        self.assertEqual(compatible["effective_assessments"][0]["delivery_binding"], "LEGACY_UNKNOWN")
        self.assertIsNone(compatible["effective_assessments"][0]["delivery_id"])

    def test_attempt_denominators_include_complete_failed_and_cancelled(self):
        events = [
            self.selection("complete-selection", "complete", outcome="complete"),
            self.assessment("complete-grade", "complete", 5),
            self.selection("failed-selection", "failed", outcome="failed"),
            self.selection("cancelled-selection", "cancelled", outcome="cancelled"),
        ]

        result = self.analyze(events)

        self.assertEqual(result["attempt_summary"], {
            "recorded_attempts": 3,
            "assessed_attempts": 1,
            "unassessed_attempts": 2,
            "quarantined_attempts": 0,
            "outcome_unknown_attempts": 0,
            "outcomes": {"cancelled": 1, "complete": 1, "failed": 1},
        })
        route = result["by_requested_route"]["gpt-test / high"]
        self.assertEqual(route["attempt_summary"]["recorded_attempts"], 3)
        self.assertEqual(route["assessed_summary"]["assessed_deliveries"], 1)

    def test_malformed_v1_history_quarantines_only_its_attempt(self):
        valid = self.assessment("valid", "valid-attempt", 5,
                                subject=self.repaired_subject)
        cases = {
            "rework": lambda event: event["assessment"].__setitem__("rework", {}),
            "parent_task": lambda event: event.__setitem__("parent_task", []),
        }
        for label, mutate in cases.items():
            malformed = self.assessment("legacy", "legacy-attempt", 4, schema=V1)
            mutate(malformed)
            with self.subTest(label=label):
                result = self.analyze([malformed, valid])
                self.assertEqual(result["attempt_summary"]["recorded_attempts"], 2)
                self.assertEqual(result["attempt_summary"]["quarantined_attempts"], 1)
                self.assertEqual(result["assessed_summary"]["grades"]["correctness"]["distribution"], {5: 1})
                self.assertIn("legacy", json.dumps(result["record_validation_issues"]))

    def test_null_historical_rework_uses_unknown_bucket(self):
        unknown = self.assessment("unknown", "attempt-unknown", 3, schema=V1)
        unknown["assessment"]["rework"] = None
        minor = self.assessment("minor", "attempt-minor", 4, schema=V1)
        minor["assessment"]["rework"] = "minor"

        result = self.analyze([unknown, minor])

        self.assertEqual(result["issues"], [])
        self.assertEqual(result["assessed_summary"]["rework"], {"UNKNOWN": 1, "minor": 1})

    def test_verification_receipt_refs_are_strictly_validated(self):
        absolute = str((self.root / "missing-receipt.json").resolve())
        cases = {
            "scorecard-list": ("scorecard_ref", []),
            "scorecard-relative": ("scorecard_ref", {"path": "relative.json", "sha256": "a" * 64}),
            "scorecard-hash": ("scorecard_ref", {"path": absolute, "sha256": "bad"}),
            "result-list": ("score_result_ref", []),
            "result-relative": ("score_result_ref", {"path": "relative.json", "sha256": "a" * 64}),
            "result-hash": ("score_result_ref", {"path": absolute, "sha256": "bad"}),
        }
        for label, (field, value) in cases.items():
            event = self.assessment("grade", "attempt", 5)
            event["verification"][field] = value
            with self.subTest(label=label):
                result = self.analyze([event])
                self.assertEqual(result["quarantined_event_ids"], ["grade"])
                self.assertIn("invalid evidence reference", json.dumps(result["record_validation_issues"]))

    def test_conflicting_event_id_across_attempts_quarantines_both(self):
        first = self.selection("shared-id", "attempt-a", outcome="failed")
        second = self.selection("shared-id", "attempt-b", outcome="cancelled")

        result = self.analyze([first, second])

        self.assertEqual(result["excluded_attempts"], ["attempt-a", "attempt-b"])
        self.assertEqual(result["attempt_summary"]["recorded_attempts"], 2)
        self.assertEqual(result["attempt_summary"]["quarantined_attempts"], 2)
        unknown = result["by_requested_route"]["UNKNOWN / UNKNOWN"]["attempt_summary"]
        self.assertEqual((unknown["recorded_attempts"], unknown["quarantined_attempts"]), (2, 2))

    def test_v1_path_only_refs_are_reported_unbound_but_v2_rejects_them(self):
        legacy = self.assessment("legacy", "legacy-attempt", 4, schema=V1)
        legacy["task_input_refs"] = [str((self.root / "legacy-input.txt").resolve())]
        legacy["evidence_refs"] = [{"path": str((self.root / "legacy-evidence.txt").resolve())}]
        legacy["assessment"]["verification_performed"] = ["read report", "checked finding"]
        result = self.analyze([legacy])
        self.assertEqual(result["issues"], [])
        self.assertEqual(result["compatibility"]["legacy_v1_unpinned_references"],
                         [{"event_id": "legacy", "references": 2}])

        strict = self.assessment("strict", "strict-attempt", 5)
        strict["evidence_refs"] = [{"path": str((self.root / "strict-evidence.txt").resolve())}]
        result = self.analyze([strict])
        self.assertEqual(result["quarantined_event_ids"], ["strict"])
        self.assertIn("invalid evidence reference", json.dumps(result["record_validation_issues"]))

    def test_long_correction_chain_is_iterative_and_uses_tail(self):
        events = [self.assessment("grade-0", "attempt", 3, delivery_id="delivery-one")]
        target = "grade-0"
        for index in range(1, 1051):
            eid = f"grade-{index}"
            events.append(self.regrade(eid, target, "attempt", 5))
            target = eid

        result = self.analyze(events)

        self.assertEqual(result["correction_events"], 1050)
        self.assertEqual(result['issues'], [])
        self.assertEqual(result["effective_assessments"][0]["event_id"], "grade-1050")
        self.assertEqual(result["assessed_summary"]["grades"]["correctness"]["distribution"], {5: 1})

    def test_cli_reports_structured_quarantine_and_envelope_rejection(self):
        malformed = self.selection("known", "attempt")
        malformed["measurements"] = []
        events_path = self.root / "malformed.json"
        events_path.write_text(json.dumps([malformed]), encoding="utf-8")
        input_path = self.write_input_list([self.ref(events_path)])
        stdout, stderr = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
            status = dm.main(["analyze", str(input_path)])
        self.assertEqual(status, 1)
        self.assertEqual(stderr.getvalue(), "")
        self.assertEqual(json.loads(stdout.getvalue())["quarantined_event_ids"], ["known"])

        broken_path = self.root / "broken.json"
        broken_path.write_text(json.dumps([{"schema_version": V2, "event": "selection"}]), encoding="utf-8")
        broken_inputs = self.write_input_list([self.ref(broken_path)])
        stdout, stderr = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
            status = dm.main(["analyze", str(broken_inputs)])
        self.assertEqual(status, 2)
        self.assertEqual(stdout.getvalue(), "")
        self.assertEqual(json.loads(stderr.getvalue())["status"], "REJECTED")

    def test_ordinal_centers_never_invent_half_grade(self):
        result = self.analyze([
            self.assessment("low", "attempt-low", 4),
            self.assessment("high", "attempt-high", 5, subject=self.repaired_subject),
        ])
        correctness = result["assessed_summary"]["grades"]["correctness"]
        self.assertEqual(correctness["central_grades"], {"lower": 4, "upper": 5})
        self.assertNotIn("median", correctness)

    def test_snapshot_remains_reproducible_after_source_append_and_never_overwrites(self):
        source = self.root / "observations.jsonl"
        original_event = self.selection("selection", "attempt", outcome="failed")
        source.write_text(json.dumps(original_event) + "\n", encoding="utf-8", newline="\n")
        source_ref = self.ref(source, origin="shared-log")
        destination = self.root / "snapshot"

        report = dm.snapshot_inputs([source_ref], destination)
        self.assertEqual(report["status"], "SNAPSHOT_CREATED")
        self.assertTrue((destination / "snapshot-report.json").is_file())
        self.assertTrue((destination / "inputs.json").is_file())
        self.assertTrue((destination / "delegation_metrics.py").is_file())
        self.assertEqual(len(list((destination / "snapshots").iterdir())), 1)
        source.write_text(source.read_text(encoding="utf-8") + json.dumps(
            self.selection("later", "later", outcome="cancelled")) + "\n", encoding="utf-8")

        manifest = dm.strict_json(dm.pinned(report["input_manifest"]))
        pinned_report = dm.analyze(manifest)
        self.assertEqual(pinned_report["attempt_summary"]["recorded_attempts"], 1)
        with self.assertRaisesRegex(ValueError, "snapshot mismatch"):
            dm.analyze([source_ref])
        report_hash = hashlib.sha256((destination / "snapshot-report.json").read_bytes()).hexdigest()
        with self.assertRaises(FileExistsError):
            dm.snapshot_inputs([self.ref(source, origin="shared-log")], destination)
        self.assertEqual(hashlib.sha256((destination / "snapshot-report.json").read_bytes()).hexdigest(),
                         report_hash)

    def test_snapshot_cli_emits_documented_report(self):
        source = self.root / "events.json"
        source.write_text(json.dumps([self.selection("selection", "attempt")]), encoding="utf-8")
        input_path = self.write_input_list([self.ref(source, origin="shared-log")])
        destination = self.root / "cli-snapshot"
        stdout, stderr = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
            status = dm.main(["snapshot", str(input_path), "--out-dir", str(destination)])
        self.assertEqual((status, stderr.getvalue()), (0, ""))
        result = json.loads(stdout.getvalue())
        self.assertEqual(result["status"], "SNAPSHOT_CREATED")
        self.assertEqual(Path(result["input_manifest"]["path"]), destination / "inputs.json")

    def test_automatic_pass_is_retained_despite_judgment_failure(self):
        artifact = self.root / "artifact.txt"
        artifact.write_text("exact bytes", encoding="utf-8")
        reference = self.ref(artifact)
        card = {
            "schema": "loom.delegation-scorecard.v1",
            "attempt_id": "attempt",
            "role": "review",
            "delivery_stage": "first_delivery",
            "scope": "synthetic score control",
            "planned_before_work": True,
            "checks": [{"id": "bytes", "method": "file_sha256", "required": True,
                        "artifact": reference}],
            "judgments": [{"id": "semantic", "status": "FAIL", "grader_kind": "primary_agent",
                           "criterion": "semantic correctness", "rationale": "A defect was demonstrated.",
                           "evidence_refs": [reference]}],
        }

        result = dm.score(card)

        self.assertEqual(result["automatic_gate"], "PASS")
        self.assertEqual(result["judgment_counts"], {"FAIL": 1})
        self.assertIsNone(result["overall_quality_score"])


if __name__ == "__main__":
    unittest.main()
