from __future__ import annotations

import hashlib
import importlib.util
import json
from pathlib import Path
import tempfile
import unittest

TOOL = Path(__file__).resolve().parents[1] / "delegation_metrics.py"
SPEC = importlib.util.spec_from_file_location("delegation_metrics_followups", TOOL)
dm = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None
SPEC.loader.exec_module(dm)

V1 = "loom.delegation-observation.v1"
V2 = "loom.delegation-observation.v2"
OLD = "loom.subjective.v1-0-4"
NEW = "loom.subjective.v2-1-7"


class DelegationFollowupTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.serial = 0
        evidence = self.root / "evidence.txt"
        evidence.write_text("evidence", encoding="utf-8")
        self.evidence = self.ref(evidence)

    def ref(self, path):
        return {"path": str(path.resolve()), "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}

    def event(self, kind, eid, attempt="attempt-1", schema=V2, **extra):
        result = {
            "schema_version": schema, "event": kind, "event_id": eid,
            "attempt_id": attempt,
            "recorded_at": "2026-09-10T12:00:00+00:00", "retrospective": False,
            "policy_version": "test-policy", "task_family": "review",
            "task_summary": "Synthetic follow-up regression.", "parent_task": "parent",
            "agent_task": "bounded child review", "task_input_refs": [],
            "requested_model": "gpt-test", "requested_effort": "high",
            "confirmed_model": None, "confirmed_effort": None, "confirmation_source": None,
            "selection": {"goal": "quality", "difficulty": "medium", "risk": "medium",
                          "scope": "review", "reason": "exercise follow-up semantics",
                          "alternatives_considered": []},
            "outcome": "complete", "measurements": None, "assessment": None,
            "evidence_refs": [], "limitations": [],
        }
        if schema == V2:
            result["subject_kind"] = "subagent"
        result.update(extra)
        return result

    def assessment(self, eid="assessment-1", attempt="attempt-1", schema=V2,
                   score=4, record=None):
        if record is None:
            record = {
                "rubric_version": NEW if schema == V2 else OLD,
                "grader": "primary", "kind": "subjective", "confidence": "high",
                "rework": "none", "rationale": "Synthetic evidence supports the grade.",
                "verification_performed": "Inspected the synthetic delivered subject.",
                "correctness": score, "assigned_scope_coverage": None,
                "usability": None, "scope_discipline": None,
            }
        extra = {"assessment": record, "evidence_refs": [self.evidence]}
        if schema == V2:
            extra.update({
                "delivery_id": f"delivery-{eid}", "delivered_subject": self.evidence,
                "verification": {"task_instance_id": attempt, "role": "review",
                                 "delivery_stage": "first_delivery",
                                 "checked_scope": ["synthetic fixture"], "unchecked_scope": []},
            })
        return self.event("assessment", eid, attempt, schema, **extra)

    def regrade(self, eid, target, score, attempt="attempt-1", schema=V2):
        original = self.assessment("assessment-1", attempt, schema, score)
        extra = {
            "supersedes_event_id": target,
            "assessment": dict(original["assessment"], correctness=score),
            "evidence_refs": [self.evidence],
        }
        if schema == V2:
            extra.update(delivery_id=original["delivery_id"],
                         delivered_subject=original["delivered_subject"],
                         verification=original["verification"])
        return self.event("correction", eid, attempt, schema, **extra)

    def finding(self, eid, target="assessment-1", attempt="attempt-1",
                finding_id="finding-1", event_kind="followup_finding", supersedes=None, **changes):
        record = {
            "finding_id": finding_id,
            "related_assessment_event_id": target,
            "discovered_at": "2026-09-10T12:00:00+00:00",
            "assigned_obligation": "Check the assigned contract.",
            "causal_trace": "The delivered result omitted the required case.",
            "handoff_boundary": "unknown",
            "rationale": "Evidence demonstrates the stated finding.",
            "kind": "missed_in_scope",
            "attribution": "suspected",
            "severity": "unknown",
            "evidence_refs": [self.evidence],
            "grade_review": "pending",
        }
        record.update(changes)
        if "handoff_boundary" not in changes and record["attribution"] == "confirmed":
            record["handoff_boundary"] = "subagent_delivery"
        if "handoff_boundary" not in changes and record["attribution"] == "not_attributable":
            record["handoff_boundary"] = "post_delivery"
        extra = {"finding": record}
        if supersedes is not None:
            extra["supersedes_event_id"] = supersedes
        return self.event(event_kind, eid, attempt, V2, **extra)

    def analyze(self, events, *, allow_legacy_v2=False):
        self.serial += 1
        path = self.root / f"events-{self.serial}.json"
        path.write_text(json.dumps(events), encoding="utf-8", newline="\n")
        return dm.analyze([self.ref(path)], allow_legacy_v2=allow_legacy_v2)

    def withdrawal_events(self, review, regrade_id=None, include_new=False):
        events = [self.assessment(score=7), self.regrade("grade-1", "assessment-1", 4)]
        first = self.finding("finding-event-1", attribution="confirmed", severity="material",
                             grade_review="reassessed", reassessment_event_id="grade-1")
        if include_new:
            events.append(self.regrade("grade-2", "grade-1", 6))
        changes = {"attribution": "not_attributable", "severity": "unknown", "grade_review": review}
        if regrade_id is not None:
            changes["reassessment_event_id"] = regrade_id
        events.extend([first, self.finding("finding-event-2", event_kind="correction",
                                           supersedes="finding-event-1", **changes)])
        return events

    def test_conflicting_orphan_finding_corrections_do_not_invent_assignments(self):
        original = self.finding('finding-original')
        correction = self.finding('finding-correction', event_kind='correction',
                                  supersedes='finding-original', rationale='First version')
        conflict = self.finding('finding-correction', event_kind='correction',
                                supersedes='finding-original', rationale='Conflicting version')
        for variants in ([correction, conflict], [conflict, correction]):
            with self.subTest(first_rationale=variants[0]['finding']['rationale']):
                result = self.analyze([original, *variants])
                self.assertIn('conflicting event ID: finding-correction', result['issues'])
                self.assertEqual(result['attempt_summary']['recorded_attempts'], 0)
                self.assertEqual(result['assessed_summary']['assessed_deliveries'], 0)
                self.assertEqual(result['orphan_finding_attempt_ids'], ['attempt-1'])

    def test_v2_accepts_explicit_endpoints_and_null(self):
        events = [self.assessment("low", "a", score=1),
                  self.assessment("high", "b", score=7),
                  self.assessment("null", "c", score=None)]
        grades = self.analyze(events)["assessed_summary"]["grade_cohorts"][NEW]
        self.assertEqual((grades["minimum"], grades["maximum"]), (1, 7))
        self.assertEqual(grades["grades"]["correctness"]["distribution"], {1: 1, 7: 1})
        self.assertEqual(grades["grades"]["correctness"]["missing"], 1)

    def test_v2_rejects_zero_eight_and_bool(self):
        for value in (0, 8, True):
            with self.subTest(value=value):
                result = self.analyze([self.assessment(score=value)])
                self.assertEqual(result["attempt_summary"]["quarantined_attempts"], 1)
                self.assertIn("invalid subjective grade", json.dumps(result["record_validation_issues"]))

    def test_v2_rejects_missing_or_unknown_rubric(self):
        for rubric in (None, "loom.subjective.unknown"):
            record = {"correctness": 4}
            if rubric is not None:
                record["rubric_version"] = rubric
            with self.subTest(rubric=rubric):
                result = self.analyze([self.assessment(record=record)])
                self.assertEqual(result["attempt_summary"]["quarantined_attempts"], 1)
                self.assertIn("rubric", json.dumps(result["record_validation_issues"]))

    def test_v1_retains_zero_to_four_scale(self):
        result = self.analyze([self.assessment("low", "a", V1, 0),
                               self.assessment("high", "b", V1, 4)])
        cohort = result["assessed_summary"]["grade_cohorts"][OLD]
        self.assertEqual((cohort["minimum"], cohort["maximum"]), (0, 4))
        self.assertEqual(cohort["grades"]["correctness"]["distribution"], {0: 1, 4: 1})

    def test_mixed_rubrics_are_cohorted_never_pooled(self):
        result = self.analyze([self.assessment("old", "a", V1, 4),
                               self.assessment("new", "b", V2, 7)])
        self.assertIsNone(result["assessed_summary"]["grades"])
        self.assertEqual(set(result["assessed_summary"]["grade_cohorts"]), {OLD, NEW})

    def test_v2_rejects_legacy_grade_aliases(self):
        record = {"rubric_version": NEW, "coverage": 5}
        result = self.analyze([self.assessment(record=record)])
        self.assertEqual(result["attempt_summary"]["quarantined_attempts"], 1)
        self.assertIn("canonical dimension", json.dumps(result["record_validation_issues"]))

    def test_assessment_correction_cannot_switch_rubric(self):
        original = self.assessment(schema=V1, score=4)
        result = self.analyze([original, self.regrade("correction-1", "assessment-1", 7)])
        self.assertEqual(result["excluded_attempts"], ["attempt-1"])
        self.assertIn("assessment correction cannot switch rubric", result["issues"])

    def test_pending_confirmed_and_rejected_attributions(self):
        events = []
        states = [("suspected", "unknown", "pending"),
                  ("confirmed", "material", "unchanged_justified"),
                  ("not_attributable", "unknown", "not_applicable")]
        for index, (attribution, severity, review) in enumerate(states):
            attempt, aid, fid = f"attempt-{index}", f"assessment-{index}", f"finding-{index}"
            events.extend([self.assessment(aid, attempt), self.finding(
                f"finding-event-{index}", aid, attempt, fid,
                attribution=attribution, severity=severity, grade_review=review)])
        followups = self.analyze(events)["followup_findings"]
        self.assertEqual(followups["by_attribution"],
                         {"suspected": 1, "confirmed": 1, "not_attributable": 1})
        self.assertEqual(followups["pending_event_ids"], ["finding-event-0"])

    def test_finding_must_reference_same_attempt_assessment(self):
        result = self.analyze([self.assessment(attempt="attempt-a"),
                               self.finding("finding-event", attempt="attempt-b")])
        self.assertEqual(result["followup_findings"]["invalid_event_ids"], ["finding-event"])
        self.assertTrue(any("same attempt" in issue for issue in result["issues"]))

    def test_finding_correction_cannot_change_identity_or_link(self):
        for changes in ({"finding_id": "other"}, {"related_assessment_event_id": "other"}):
            original = self.finding("finding-event-1")
            corrected = self.finding("finding-event-2", event_kind="correction",
                                     supersedes="finding-event-1", **changes)
            with self.subTest(changes=changes):
                result = self.analyze([self.assessment(), original, corrected])
                self.assertEqual(result["excluded_attempts"], ["attempt-1"])
                self.assertTrue(any("identity/linkage" in issue for issue in result["issues"]))

    def test_valid_finding_correction_updates_adjudication(self):
        original = self.finding("finding-event-1")
        corrected = self.finding("finding-event-2", event_kind="correction",
                                 supersedes="finding-event-1", attribution="confirmed",
                                 severity="material", grade_review="unchanged_justified")
        followups = self.analyze([self.assessment(), original, corrected])["followup_findings"]
        self.assertEqual([item["event_id"] for item in followups["items"]], ["finding-event-2"])
        self.assertEqual(followups["by_attribution"], {"confirmed": 1})

    def test_rediscovery_counts_one_unique_finding(self):
        events = [self.assessment("a1", "attempt-a"), self.assessment("a2", "attempt-b"),
                  self.finding("f1", "a1", "attempt-a", "shared-finding"),
                  self.finding("f2", "a2", "attempt-b", "shared-finding")]
        followups = self.analyze(events)["followup_findings"]
        self.assertEqual((followups["attribution_records"], followups["unique_findings"]), (2, 1))

    def test_duplicate_active_finding_attempt_is_quarantined(self):
        events = [self.assessment(), self.finding("f1"), self.finding("f2")]
        followups = self.analyze(events)["followup_findings"]
        self.assertEqual(followups["items"], [])
        self.assertEqual(followups["invalid_event_ids"], ["f1", "f2"])
        self.assertTrue(followups["attention_required"])

    def test_confirmed_finding_requires_severity_evidence_and_review(self):
        cases = [
            {"severity": "unknown", "grade_review": "unchanged_justified"},
            {"severity": "material", "grade_review": "unchanged_justified", "evidence_refs": []},
            {"severity": "material", "grade_review": "not_applicable",
             "handoff_boundary": "subagent_delivery"},
        ]
        for changes in cases:
            with self.subTest(changes=changes):
                finding = self.finding("f", attribution="confirmed", **changes)
                followups = self.analyze([self.assessment(), finding])["followup_findings"]
                self.assertEqual(followups["invalid_event_ids"], ["f"])

    def test_explicit_primary_subject_is_rejected(self):
        event = self.assessment()
        event["subject_kind"] = "primary"
        with self.assertRaisesRegex(ValueError, "subagent-only"):
            self.analyze([event])

    def test_subject_scope_and_transition_count_are_reported(self):
        event = self.assessment()
        event.pop("subject_kind")
        result = self.analyze([event], allow_legacy_v2=True)
        self.assertEqual(result["subject_scope"], "SUBAGENT_ONLY")
        self.assertEqual(result["v2_missing_subject_kind"], 1)
        self.assertEqual(result["compatibility"]["policy"], "legacy-v2-unbound-2026-09-10")

    def test_handoff_boundary_constrains_attribution(self):
        valid = self.finding("valid", attribution="confirmed", severity="material",
                             grade_review="unchanged_justified",
                             handoff_boundary="subagent_delivery")
        self.assertEqual(self.analyze([self.assessment(), valid])["issues"], [])
        invalid = self.finding("invalid", attribution="confirmed", severity="material",
                               grade_review="unchanged_justified",
                               handoff_boundary="post_delivery")
        result = self.analyze([self.assessment(), invalid])
        self.assertIn("invalid", result["followup_findings"]["invalid_event_ids"])

    def test_post_delivery_issue_is_not_attributable(self):
        finding = self.finding("later", attribution="not_attributable",
                               severity="unknown", grade_review="not_applicable",
                               handoff_boundary="post_delivery")
        followups = self.analyze([self.assessment(), finding])["followup_findings"]
        self.assertEqual(followups["by_attribution"], {"not_attributable": 1})

    def test_naive_discovery_time_is_invalid(self):
        finding = self.finding("f", discovered_at="2026-09-10T12:00:00")
        followups = self.analyze([self.assessment(), finding])["followup_findings"]
        self.assertEqual(followups["invalid_event_ids"], ["f"])

    def test_followup_record_does_not_add_an_attempt(self):
        result = self.analyze([self.assessment(), self.finding("f")])
        self.assertEqual(result["attempt_summary"]["recorded_attempts"], 1)
        self.assertEqual(result["followup_findings"]["attribution_records"], 1)

    def test_standalone_orphan_finding_is_not_an_unassessed_attempt(self):
        result = self.analyze([self.finding("orphan")])
        self.assertEqual(result["attempt_summary"]["recorded_attempts"], 0)
        self.assertEqual(result["unassessed_attempts"], [])
        self.assertEqual(result["followup_findings"]["invalid_event_ids"], ["orphan"])

    def test_v2_finding_can_reassess_v1_attempt_on_old_scale(self):
        result = self.analyze([
            self.assessment(schema=V1, score=4),
            self.regrade("legacy-regrade", "assessment-1", 2, schema=V1),
            self.finding("later", attribution="confirmed", severity="material",
                         grade_review="reassessed", reassessment_event_id="legacy-regrade"),
        ])
        self.assertEqual(result["issues"], [])
        self.assertEqual(set(result["assessed_summary"]["grade_cohorts"]), {OLD})
        self.assertEqual(result["assessed_summary"]["grades"]["correctness"]["distribution"], {2: 1})

    def test_withdrawal_pending_grade_review_stays_visible(self):
        result = self.analyze(self.withdrawal_events("pending"))
        self.assertEqual(result["issues"], [])
        self.assertEqual(result["followup_findings"]["pending_event_ids"], ["finding-event-2"])
        self.assertTrue(result["followup_findings"]["attention_required"])
        self.assertEqual(result["reassessed_attempts"][0]["current_event_id"], "grade-1")

    def test_grade_correction_exposes_original_and_current_history(self):
        result = self.analyze([self.assessment(score=7),
                               self.regrade("grade-1", "assessment-1", 4)])
        history = result["reassessed_attempts"]
        self.assertEqual(len(history), 1)
        self.assertEqual((history[0]["original_event_id"], history[0]["current_event_id"]),
                         ("assessment-1", "grade-1"))
        self.assertEqual((history[0]["original_assessment"]["correctness"],
                          history[0]["current_assessment"]["correctness"]), (7, 4))

    def test_withdrawal_after_regrade_needs_grade_review(self):
        result = self.analyze(self.withdrawal_events("not_applicable"))
        self.assertIn("finding-event-2", result["followup_findings"]["invalid_event_ids"])
        self.assertTrue(any("changed adjudication needs grade review" in issue for issue in result["issues"]))

    def test_withdrawal_cannot_reuse_stale_regrade(self):
        result = self.analyze(self.withdrawal_events("reassessed", "grade-1"))
        self.assertIn("finding-event-2", result["followup_findings"]["invalid_event_ids"])
        self.assertTrue(any("reuses stale reassessment" in issue for issue in result["issues"]))

    def test_withdrawal_accepts_new_same_scale_regrade(self):
        result = self.analyze(self.withdrawal_events("reassessed", "grade-2", include_new=True))
        followups = result["followup_findings"]
        self.assertEqual([item["event_id"] for item in followups["items"]], ["finding-event-2"])
        self.assertEqual(followups["invalid_event_ids"], [])
        self.assertEqual(result["reassessed_attempts"][0]["current_event_id"], "grade-2")

    def test_cross_attempt_correction_preserves_original_grade(self):
        original = self.assessment(attempt="attempt-a", score=7)
        hostile = self.regrade("hostile", "assessment-1", 1, attempt="attempt-b")
        result = self.analyze([original, hostile])
        cohort = result["assessed_summary"]["grade_cohorts"][NEW]
        self.assertEqual(cohort["grades"]["correctness"]["distribution"], {7: 1})
        self.assertEqual(result["excluded_attempts"], ["attempt-b"])
        self.assertIn("cross-attempt correction", result["issues"])


if __name__ == "__main__":
    unittest.main()
