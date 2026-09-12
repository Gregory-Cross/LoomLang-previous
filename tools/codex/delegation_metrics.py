"""Local evidence summaries; no model calls, log mutation or quality leaderboard."""
from __future__ import annotations
import argparse
from collections import Counter, defaultdict
from datetime import datetime
import hashlib
import json
import math
from pathlib import Path, PurePosixPath
import re
import sys

HASH = re.compile(r"[0-9a-f]{64}")
DIMENSIONS = ("correctness", "assigned_scope_coverage", "usability", "scope_discipline")
LEGACY_ALIASES = {"assigned_scope_coverage": "coverage", "usability": "usability_review_burden"}
V1 = "loom.delegation-observation.v1"
V2 = "loom.delegation-observation.v2"
OLD_RUBRIC = "loom.subjective.v1-0-4"
NEW_RUBRIC = "loom.subjective.v2-1-7"
RUBRICS = {OLD_RUBRIC: (0, 4), NEW_RUBRIC: (1, 7)}
OUTCOMES = {"pending", "complete", "partial", "blocked", "failed", "cancelled"}
INTERVALS = {"dispatch_to_observed_result", "verification", "integration", "actual_runtime_when_exposed"}
LIMIT_REASONS = {"verification_limited", "demonstrated_defect", "mixed", "none", "unknown"}
LEGACY_POLICY = "legacy-v2-unbound-2026-09-10"


def require(condition, message):
    if not condition:
        raise ValueError(message)


def strict_json(data):
    def pairs(items):
        result = {}
        for key, value in items:
            require(key not in result, f"duplicate JSON key: {key}")
            result[key] = value
        return result
    def constant(value):
        raise ValueError(f"nonfinite JSON constant: {value}")
    def number(value):
        result = float(value)
        require(math.isfinite(result), "nonfinite JSON number")
        return result
    return json.loads(data.decode("utf-8-sig") if isinstance(data, bytes) else data,
                      object_pairs_hook=pairs, parse_constant=constant, parse_float=number)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def canonical(value):
    return json.dumps(value, sort_keys=True, ensure_ascii=False, allow_nan=False)


def pinned(ref):
    require(isinstance(ref, dict) and isinstance(ref.get("path"), str), "invalid file reference")
    require(isinstance(ref.get("sha256"), str) and HASH.fullmatch(ref["sha256"]), "invalid SHA256")
    path = Path(ref["path"])
    require(path.is_absolute(), "evidence paths must be absolute")
    data = path.read_bytes()
    require(digest(data) == ref["sha256"], f"snapshot mismatch: {path}")
    return data


def records(data):
    text = data.decode("utf-8-sig").strip()
    require(bool(text), "empty observation input")
    if text.startswith("["):
        result = strict_json(text)
        require(isinstance(result, list), "expected event array")
        return result
    return [strict_json(line) for line in text.splitlines() if line.strip()]


def event_content(event):
    # Only historical unbound copies retain timestamp-insensitive deduplication.
    # New backfill must preserve the original recording time and exact event.
    return canonical({k: v for k, v in event.items()
                      if k != "recorded_at" or event.get("delivery_id") is not None})


def nonempty(value):
    return isinstance(value, str) and bool(value.strip())


def reference_shape(ref):
    require(isinstance(ref, dict) and nonempty(ref.get("path")) and
            Path(ref["path"]).is_absolute() and isinstance(ref.get("sha256"), str) and
            HASH.fullmatch(ref["sha256"]), "invalid evidence reference")


def legacy_reference_shape(ref):
    """V1 used path-only references and explicit unknown hashes; never pin them by inference."""
    if isinstance(ref, str):
        require(nonempty(ref) and Path(ref).is_absolute(), 'invalid legacy evidence path')
        return False
    require(isinstance(ref, dict) and nonempty(ref.get('path')) and Path(ref['path']).is_absolute(),
            'invalid legacy evidence reference')
    if ref.get('sha256') is None:
        return False
    reference_shape(ref)
    return True


def string_list(value, label):
    require(isinstance(value, list) and all(nonempty(x) for x in value), f"invalid {label} list")


def timestamp(value, label):
    require(nonempty(value), f"invalid {label} timestamp")
    require(datetime.fromisoformat(value).tzinfo is not None, f"{label} needs timezone")


def finite_nonnegative(value):
    return type(value) in (int, float) and value >= 0 and (type(value) is int or math.isfinite(value))


def validate_measurements(value, strict):
    require(value is None or isinstance(value, dict), "measurements must be object or null")
    if value is None:
        return
    for field in ("elapsed_seconds", "monetary_cost"):
        x = value.get(field)
        require(x is None or finite_nonnegative(x), f"invalid measurements.{field}")
    for field in ("input_tokens", "output_tokens", "cached_tokens"):
        x = value.get(field)
        require(x is None or (type(x) is int and x >= 0), f"invalid measurements.{field}")
    for field in ("telemetry_source", "currency"):
        require(value.get(field) is None or nonempty(value[field]), f"invalid measurements.{field}")
    if strict and value.get("monetary_cost") is not None:
        require(nonempty(value.get("currency")), "monetary_cost requires currency")
    if value.get("elapsed_interval") is not None:
        require(value["elapsed_interval"] in INTERVALS, "invalid elapsed_interval")
    durations = value.get("durations", [])
    require(isinstance(durations, list), "durations must be list")
    for duration in durations:
        require(isinstance(duration, dict), "duration must be object")
        require(isinstance(duration.get("interval"), str) and duration["interval"] in INTERVALS,
                "invalid duration interval")
        require(finite_nonnegative(duration.get("seconds")), "invalid duration seconds")
        require(nonempty(duration.get("source")), "duration requires source")


def delivery_identity(event, allow_legacy_v2):
    verification = event.get("verification")
    require(verification is None or isinstance(verification, dict), "verification must be object or null")
    stage = (verification or {}).get("delivery_stage")
    require(stage is None or nonempty(stage), "invalid delivery_stage")
    identity, subject = event.get("delivery_id"), event.get("delivered_subject")
    prior = event.get("prior_delivery_id")
    require(prior is None or nonempty(prior), "invalid prior_delivery_id")
    if identity is None and subject is None:
        require(prior is None, "unbound delivery cannot link prior delivery")
        require(event["schema_version"] == V1 or allow_legacy_v2,
                "v2 assessment requires delivery_id and delivered_subject; legacy compatibility is explicit")
        return (None, None, None, stage)
    require(nonempty(identity), "invalid delivery_id")
    reference_shape(subject)
    require(nonempty(stage), "bound delivery requires delivery_stage")
    require(prior != identity, "delivery cannot precede itself")
    return (identity, canonical(subject), prior, stage)


def validate_event(event, role, allow_legacy_v2):
    """Shape, not truth. Historical invalid events remain diagnosed in reports."""
    strict = event["schema_version"] == V2
    for field in ("selection", "assessment", "verification", "finding"):
        if field in event:
            require(event[field] is None or isinstance(event[field], dict), f"{field} must be object or null")
    for field in ("task_input_refs", "evidence_refs"):
        if field in event or strict:
            require(isinstance(event.get(field), list), f"{field} must be list")
            for ref in event[field]:
                reference_shape(ref) if strict else legacy_reference_shape(ref)
    if "limitations" in event or strict:
        string_list(event.get("limitations"), "limitations")
    for field in ("requested_model", "requested_effort", "confirmed_model", "confirmed_effort", "confirmation_source"):
        if strict: require(field in event, f"missing {field}")
        require(event.get(field) is None or nonempty(event[field]), f"invalid {field}")
    if event.get("confirmed_model") is not None or event.get("confirmed_effort") is not None:
        require(nonempty(event.get("confirmation_source")), "confirmed identity requires confirmation_source")
    if strict or "recorded_at" in event: timestamp(event.get("recorded_at"), "recorded_at")
    if strict or "retrospective" in event:
        require(type(event.get("retrospective")) is bool, "retrospective must be boolean")
    if strict:
        require(event.get("subject_kind") == "subagent" or
                (allow_legacy_v2 and event.get("subject_kind") is None), "v2 subject_kind requires subagent")
        for field in ("policy_version", "task_family", "task_summary", "parent_task", "agent_task"):
            require(nonempty(event.get(field)), f"missing or invalid {field}")
        require("measurements" in event and "assessment" in event, "missing measurements or assessment field")
    elif event.get("task_family") is not None:
        require(nonempty(event["task_family"]), "invalid task_family")
    if not strict:
        for field in ('policy_version', 'task_summary', 'parent_task', 'agent_task', 'related_attempt_id'):
            require(event.get(field) is None or nonempty(event[field]), f'invalid {field}')
    if strict or "outcome" in event:
        require(isinstance(event.get("outcome"), str) and event["outcome"] in OUTCOMES, "invalid outcome")
    validate_measurements(event.get("measurements"), strict)
    selection = event.get("selection")
    if strict:
        require(isinstance(selection, dict), "selection must be object")
        require(isinstance(selection.get("goal"), str) and selection["goal"] in
                {"usage", "latency", "context", "quality", "balanced"}, "invalid selection.goal")
        for field in ("difficulty", "risk"):
            require(field in selection and (selection[field] is None or
                    isinstance(selection[field], str) and selection[field] in {"low", "medium", "high"}),
                    f"invalid selection.{field}")
        for field in ("scope", "reason"):
            require(nonempty(selection.get(field)), f"missing selection.{field}")
        string_list(selection.get("alternatives_considered"), "selection.alternatives_considered")
    elif selection:
        for field in ("difficulty", "risk"):
            require(selection.get(field) is None or nonempty(selection[field]), f"invalid selection.{field}")
    if role == "assessment":
        rubric = rubric_for(event)
        grade_summary([event], rubric)  # All historical grades, not just effective tails.
        delivery_identity(event, allow_legacy_v2)
        assessment = event["assessment"]
        for field in ('grader', 'kind', 'confidence', 'rework', 'rationale'):
            require(assessment.get(field) is None or nonempty(assessment[field]), f'invalid assessment.{field}')
        verification_text = assessment.get('verification_performed')
        if not strict and isinstance(verification_text, list):
            string_list(verification_text, 'legacy assessment.verification_performed')
        else:
            require(verification_text is None or nonempty(verification_text), 'invalid assessment.verification_performed')
        if strict:
            require(assessment.get("grader") == "primary" and assessment.get("kind") == "subjective",
                    "assessment requires attributed primary subjective judgment")
            require(isinstance(assessment.get("confidence"), str) and assessment["confidence"] in
                    {"low", "medium", "high"}, "invalid assessment confidence")
            require(isinstance(assessment.get("rework"), str) and assessment["rework"] in
                    {"none", "minor", "major", "discarded", "unknown"}, "invalid assessment rework")
            for field in ("rationale", "verification_performed"):
                require(nonempty(assessment.get(field)), f"missing assessment.{field}")
            require(all(field in assessment for field in DIMENSIONS), "missing grade dimensions")
            require(bool(event["evidence_refs"]), "assessment requires evidence_refs")
            verification = event.get("verification")
            require(isinstance(verification, dict), "assessment requires verification object")
            for field in ("task_instance_id", "role", "delivery_stage"):
                require(nonempty(verification.get(field)), f"missing verification.{field}")
            for field in ("checked_scope", "unchecked_scope"):
                string_list(verification.get(field), "verification."+field)
        reasons = assessment.get("grade_limit_reasons", {})
        require(isinstance(reasons, dict) and set(reasons) <= set(DIMENSIONS), "invalid grade_limit_reasons")
        for value in reasons.values():
            require(isinstance(value, list) and bool(value) and all(isinstance(x, str) and x in LIMIT_REASONS for x in value),
                    "invalid grade limit reason")
    elif strict:
        require(event.get("assessment") is None, "nonassessment event has assessment payload")
    verification = event.get("verification")
    if verification:
        for field in ('scorecard_ref', 'score_result_ref'):
            if verification.get(field) is not None: reference_shape(verification[field])
        for field in ("checked_scope", "unchecked_scope"):
            if field in verification: string_list(verification[field], "verification."+field)
        rounds = verification.get("correction_rounds")
        require(rounds is None or type(rounds) is int and rounds >= 0, "invalid correction_rounds")
        cause = verification.get("repair_cause")
        require(cause is None or isinstance(cause, str) and cause in
                {"agent defect", "task change", "task ambiguity", "task change/ambiguity", "environment", "mixed", "unknown"},
                "invalid repair_cause")


def reconcile(selection, assessment):
    """Derive attribution without rewriting either historical event."""
    row = dict(assessment)
    for field in ("requested_model", "requested_effort", "task_family"):
        chosen, copied = selection.get(field), assessment.get(field)
        require(chosen is None or copied is None or chosen == copied,
                f"conflicting effective metadata: {field}")
        row[field] = chosen if chosen is not None else copied
    row["selection"] = dict(assessment.get("selection") or {})
    for field in ("difficulty", "risk"):
        chosen = (selection.get("selection") or {}).get(field)
        copied = row["selection"].get(field)
        require(chosen is None or copied is None or chosen == copied,
                f"conflicting effective metadata: selection.{field}")
        row["selection"][field] = chosen if chosen is not None else copied
    # Confirmed runtime identity and result measurements belong to assessment.
    return row


def rubric_for(row):
    assessment = row.get("assessment")
    require(isinstance(assessment, dict), "assessment event missing grade record")
    if row.get("schema_version") == V1:
        rubric = assessment.get("rubric_version", OLD_RUBRIC)
        require(rubric == OLD_RUBRIC, "v1 assessment must retain historical rubric")
    else:
        rubric = assessment.get("rubric_version")
        require(row.get("schema_version") == V2 and rubric == NEW_RUBRIC,
                "v2 assessment requires explicit strict 1-7 rubric")
    return rubric


def grade_summary(rows, rubric):
    minimum, maximum = RUBRICS[rubric]
    grades = {}
    for dimension in DIMENSIONS:
        values, alias_count = [], 0
        for row in rows:
            assessment = row.get("assessment") or {}
            value = assessment.get(dimension)
            alias = LEGACY_ALIASES.get(dimension)
            if alias and alias in assessment:
                require(rubric == OLD_RUBRIC, "v2 grades require canonical dimension names")
            if alias and assessment.get(alias) is not None:
                require(value is None or value == assessment[alias], "conflicting legacy grade alias")
                if value is None:
                    value = assessment[alias]
                    alias_count += 1
            require(value is None or (type(value) is int and minimum <= value <= maximum),
                    f"invalid subjective grade: {dimension}")
            if value is not None:
                values.append(value)
        ordered = sorted(values)
        grades[dimension] = dict(n=len(values), missing=len(rows)-len(values),
                                 distribution=dict(sorted(Counter(values).items())),
                                 central_grades=dict(lower=ordered[(len(ordered)-1)//2], upper=ordered[len(ordered)//2]) if ordered else None,
                                 top_score_count=values.count(maximum), legacy_alias_values=alias_count)
    return dict(assessed_deliveries=len(rows), minimum=minimum, maximum=maximum, grades=grades)


def summarize_rows(rows):
    grouped = defaultdict(list)
    for row in rows:
        grouped[rubric_for(row)].append(row)
    cohorts = {k: grade_summary(v, k) for k, v in sorted(grouped.items())}
    grades = next(iter(cohorts.values()))["grades"] if len(cohorts) == 1 else None if cohorts else {}
    telemetry = {}
    for field in ("elapsed_seconds", "input_tokens", "output_tokens", "cached_tokens", "monetary_cost"):
        supplied = [r for r in rows if (r.get("measurements") or {}).get(field) is not None]
        sourced = [r for r in supplied if (r.get("measurements") or {}).get("telemetry_source")]
        telemetry[field] = dict(present=len(supplied), structurally_valid=len(supplied), source_declared=len(sourced),
                                source_checked=0, missing=len(rows)-len(supplied))
    duration_records = []
    for row in rows:
        measurement = row.get("measurements") or {}
        duration_records.extend(measurement.get("durations", []))
        if measurement.get("elapsed_seconds") is not None:
            duration_records.append(dict(interval=measurement.get("elapsed_interval", "legacy_unknown"),
                                         seconds=measurement["elapsed_seconds"], source=measurement.get("telemetry_source")))
    limits = {d: dict(Counter(reason for r in rows for reason in
                             (r["assessment"].get("grade_limit_reasons", {}).get(d) or ["unknown"]))) for d in DIMENSIONS}
    return dict(attempts=len({r['attempt_id'] for r in rows}), assessed_deliveries=len(rows),
                outcomes=dict(sorted(Counter(r.get("outcome", "UNKNOWN") for r in rows).items())),
                grades=grades, grade_cohorts=cohorts,
                rework=dict(sorted(Counter((r.get("assessment") or {}).get("rework") or "UNKNOWN" for r in rows).items())),
                retrospective=sum(r.get("retrospective") is True for r in rows),
                confirmed_model_count=sum(r.get("confirmed_model") is not None for r in rows),
                difficulty_present=sum((r.get("selection") or {}).get("difficulty") is not None for r in rows),
                risk_present=sum((r.get("selection") or {}).get("risk") is not None for r in rows),
                recorded_parent_labels=len({r.get("parent_task") for r in rows}),
                telemetry=telemetry, grade_limit_reasons=limits,
                named_durations=dict(records=len(duration_records), by_interval=dict(Counter(r['interval'] for r in duration_records)),
                                     source_declared=sum(bool(r.get('source')) for r in duration_records), source_checked=0,
                                     aggregation='NO_DURATION_SUM_OR_WALL_CLOCK_INFERENCE'))


def lineage(eid, events):
    """Correction graph has already been checked for cycles and missing targets."""
    chain = []
    while True:
        chain.append(eid)
        event = events[eid]
        if event["event"] != "correction":
            return chain
        eid = event["supersedes_event_id"]


def summarize_followups(events, roles, superseded, bad_attempts, issues, invalid_records=()):
    candidates, invalid = defaultdict(list), []
    for eid, event in events.items():
        if roles.get(eid) != "followup_finding" or event["attempt_id"] in bad_attempts:
            continue
        if eid in invalid_records:
            invalid.append(eid)
            continue
        try:
            finding = event.get("finding")
            require(isinstance(finding, dict), "missing finding object")
            for key in ("finding_id", "related_assessment_event_id", "discovered_at", "assigned_obligation",
                        "causal_trace", "rationale"):
                require(isinstance(finding.get(key), str) and finding[key].strip(), f"missing finding.{key}")
            require(datetime.fromisoformat(finding["discovered_at"]).tzinfo is not None,
                    "finding discovery time needs timezone")
            target = finding["related_assessment_event_id"]
            require(roles.get(target) == "assessment" and events[target]["attempt_id"] == event["attempt_id"],
                    "finding must link an assessment of the same attempt")
            require(finding.get("kind") in ("introduced_defect", "missed_in_scope", "unsupported_claim"),
                    "invalid finding kind")
            attribution = finding.get("attribution")
            require(attribution in ("suspected", "confirmed", "not_attributable", "evidence_unavailable"), "invalid attribution")
            boundary = finding.get("handoff_boundary")
            require(boundary in ("subagent_delivery", "post_delivery", "preexisting", "unknown"),
                    "invalid handoff boundary")
            require(attribution != "confirmed" or boundary == "subagent_delivery",
                    "confirmed attribution requires subagent-delivery boundary")
            require(boundary not in ("post_delivery", "preexisting") or attribution == "not_attributable",
                    "non-subagent boundary must be not-attributable")
            require(finding.get('underlying_issue_origin', 'unknown') in
                    ('preexisting', 'subagent_change', 'post_delivery', 'unknown'), 'invalid underlying issue origin')
            require(finding.get('technical_status', 'unknown') in ('fixed', 'unresolved', 'unknown'),
                    'invalid technical status')
            require(finding.get("severity") in ("unknown", "minor", "material", "critical"), "invalid severity")
            require(attribution != "confirmed" or finding["severity"] != "unknown", "confirmed severity unknown")
            refs = finding.get("evidence_refs")
            require(isinstance(refs, list) and bool(refs), "finding requires evidence references")
            for ref in refs:
                require(isinstance(ref, dict) and isinstance(ref.get("path"), str) and Path(ref["path"]).is_absolute()
                        and isinstance(ref.get("sha256"), str) and HASH.fullmatch(ref["sha256"]),
                        "invalid finding evidence reference")
            review = finding.get("grade_review")
            require(review in ("pending", "reassessed", "unchanged_justified", "not_applicable"), "invalid grade review")
            require(attribution not in ("suspected", "evidence_unavailable") or review == "pending", "suspected or unavailable finding must remain pending")
            require(attribution != "confirmed" or review != "not_applicable", "confirmed finding needs grade review")
            ancestors = [events[x].get("finding") or {} for x in lineage(eid, events)[1:]]
            prior_regrades = [f.get("reassessment_event_id") for f in ancestors if f.get("grade_review") == "reassessed"]
            require(not prior_regrades or review != "not_applicable", "changed adjudication needs grade review")
            regrade = finding.get("reassessment_event_id")
            if review == "reassessed":
                require(isinstance(regrade, str) and regrade not in invalid_records and roles.get(regrade) == "assessment" and
                        events[regrade]["event"] == "correction" and
                        events[regrade]["attempt_id"] == event["attempt_id"] and
                        target in lineage(regrade, events)[1:], "invalid reassessment link")
                require(not prior_regrades or (regrade != prior_regrades[0] and
                        prior_regrades[0] in lineage(regrade, events)[1:]), "revised adjudication reuses stale reassessment")
            else:
                require(regrade is None, "unexpected reassessment link")
            if eid not in superseded:
                candidates[(finding["finding_id"], event["attempt_id"])].append(dict(
                    event_id=eid, attempt_id=event["attempt_id"], **finding))
        except (ValueError, KeyError, TypeError) as error:
            invalid.append(eid)
            issues.append(f"follow-up {eid}: {error}")
    effective = []
    for key, group in sorted(candidates.items()):
        if len(group) != 1:
            invalid.extend(f["event_id"] for f in group)
            issues.append(f"ambiguous active finding/attempt: {key}")
        else:
            effective.extend(group)
    pending = [f["event_id"] for f in effective if f["grade_review"] == "pending"]
    return dict(items=effective, attribution_records=len(effective),
                unique_findings=len({f["finding_id"] for f in effective}),
                by_attribution=dict(Counter(f["attribution"] for f in effective)),
                pending_event_ids=pending, invalid_event_ids=sorted(invalid),
                attention_required=bool(pending or invalid),
                causation_verified=False, historical_evidence_reopened=False)


def attempt_summary(rows):
    return dict(recorded_attempts=len(rows),
                assessed_attempts=sum(r['assessment_status']=='assessed' for r in rows),
                unassessed_attempts=sum(r['assessment_status']=='unassessed' for r in rows),
                quarantined_attempts=sum(r['assessment_status']=='quarantined' for r in rows),
                outcome_unknown_attempts=sum(r['outcome']=='UNKNOWN' for r in rows),
                outcomes=dict(sorted(Counter(r['outcome'] for r in rows).items())))


def analyze(inputs, *, allow_legacy_v2=False):
    require(isinstance(inputs, list) and bool(inputs), "inputs must be a nonempty pinned list")
    events, variants, locations = {}, defaultdict(set), defaultdict(set)
    variant_attempts = defaultdict(set)
    declared_assignment_attempts = set()
    correction_variants = []
    sources, raw_count, duplicate_count = [], 0, 0
    for source in inputs:
        data = pinned(source)
        require(source.get('origin') is None or nonempty(source['origin']), 'invalid input origin')
        batch = records(data)
        sources.append(dict(path=source["path"], sha256=source["sha256"],
                            origin=source.get("origin", "unspecified"), rows=len(batch)))
        for event in batch:
            require(isinstance(event, dict), "event must be an object")
            require(event.get("schema_version") in (V1, V2), "unsupported observation schema")
            require(event.get("subject_kind") in (None, "subagent"), "observations are subagent-only in every schema")
            require(event.get("event") in ("selection", "assessment", "correction", "followup_finding"), "invalid event type")
            require(event.get("event") != "followup_finding" or event["schema_version"] == V2,
                    "follow-up findings require v2")
            require(nonempty(event.get("event_id")), "missing event ID")
            require(nonempty(event.get("attempt_id")), "missing attempt ID")
            eid = event["event_id"]
            if event['event'] in ('selection', 'assessment'):
                declared_assignment_attempts.add(event['attempt_id'])
            raw_count += 1
            signature = event_content(event)
            if signature in variants[eid]:
                duplicate_count += 1
            elif event['event'] == 'correction':
                correction_variants.append(event)
            variants[eid].add(signature)
            variant_attempts[eid].add(event["attempt_id"])
            events.setdefault(eid, event)
            locations[eid].add(source.get("origin", "unspecified"))
    conflicts = {eid for eid, found in variants.items() if len(found) != 1}
    issues = [f"conflicting event ID: {eid}" for eid in sorted(conflicts)]
    bad_attempts = {attempt for eid in conflicts for attempt in variant_attempts[eid]}
    roles, superseded, targets, role_errors = {}, set(), Counter(), {}
    # Resolve each ancestry once, iteratively. Invalid graph edges quarantine an
    # attempt; an invalid historical grade does not erase a valid same-subject fix.
    def resolve(start):
        chain, visiting, current = [], set(), start
        try:
            while current not in roles:
                require(current not in role_errors, role_errors.get(current, "invalid ancestry"))
                require(current not in visiting, f"correction cycle: {current}")
                visiting.add(current)
                event = events[current]
                if event['event'] != 'correction':
                    require(event.get('supersedes_event_id') is None, 'noncorrection supersedes event')
                    roles[current] = event['event']
                    break
                chain.append(current)
                target = event.get('supersedes_event_id')
                require(isinstance(target, str) and target in events, f"missing correction target: {target}")
                require(events[target]['attempt_id']==event['attempt_id'], 'cross-attempt correction')
                current = target
            for eid in reversed(chain):
                event = events[eid]; target = events[event['supersedes_event_id']]
                resolved = roles[target['event_id']]
                if resolved == 'assessment':
                    require(rubric_for(event)==rubric_for(target), 'assessment correction cannot switch rubric')
                    require(delivery_identity(event, allow_legacy_v2)==delivery_identity(target, allow_legacy_v2),
                            'assessment correction changed delivery subject, identity, linkage or stage')
                if resolved == 'followup_finding':
                    require(event['schema_version']==V2, 'follow-up corrections require v2')
                    require(isinstance(event.get('finding'), dict) and isinstance(target.get('finding'), dict),
                            'finding correction requires finding objects')
                    for key in ('finding_id', 'related_assessment_event_id'):
                        require(event['finding'].get(key)==target['finding'].get(key),
                                'finding correction changed identity/linkage')
                roles[eid] = resolved
        except ValueError as error:
            for eid in visiting:
                if eid not in roles: role_errors[eid] = str(error)
            role_errors[start] = str(error)
            bad_attempts.add(events[start]['attempt_id'])
            if str(error) not in issues: issues.append(str(error))

    for eid, event in events.items():
        target = event.get("supersedes_event_id")
        if (event["event"] == "correction" and isinstance(target, str) and target in events
                and events[target]["attempt_id"] == event["attempt_id"]):
            superseded.add(target)
            targets[target] += 1
        resolve(eid)
    for target, count in targets.items():
        if count > 1:
            issues.append(f"branched correction: {target}")
            bad_attempts.add(events[target]["attempt_id"])
    invalid, validation_issues = set(), []
    for eid, event in events.items():
        if eid not in roles:
            continue
        try:
            validate_event(event, roles[eid], allow_legacy_v2)
        except (ValueError, TypeError) as error:
            invalid.add(eid)
            diagnostic = dict(event_id=eid, attempt_id=event['attempt_id'], error=str(error),
                              superseded=eid in superseded)
            validation_issues.append(diagnostic)
            issues.append(f"event {eid}: {error}")
    # Delivery IDs name exact handoffs, not arbitrary aggregation buckets. The
    # optional predecessor relation must stay within an attempt and be acyclic.
    delivery_records = {}
    for eid, event in events.items():
        if roles.get(eid) != 'assessment' or event['attempt_id'] in bad_attempts:
            continue
        try:
            identity = delivery_identity(event, allow_legacy_v2)
        except ValueError:
            continue
        if identity[0] is not None:
            key = (event['attempt_id'], identity[0])
            if key in delivery_records and delivery_records[key] != identity[1:]:
                bad_attempts.add(event['attempt_id']); issues.append(f"conflicting delivery identity: {key}")
            delivery_records[key] = identity[1:]
    done = set()
    for key in delivery_records:
        chain, seen, current = [], set(), key
        while current not in done:
            if current in seen:
                bad_attempts.add(key[0]); issues.append(f"delivery predecessor cycle: {key}"); break
            seen.add(current); chain.append(current)
            prior = delivery_records[current][1]
            if prior is None: break
            target = (key[0], prior)
            if target not in delivery_records:
                bad_attempts.add(key[0]); issues.append(f"missing prior delivery in same attempt: {key}"); break
            current = target
        done.update(chain)
    groups = defaultdict(list)
    for eid, event in events.items():
        if eid not in superseded and event["attempt_id"] not in bad_attempts:
            groups[event["attempt_id"]].append((roles[eid], event))
    assessed, selections_only, orphan_assessments, effective_selections = [], [], [], {}
    for attempt, active in sorted(groups.items()):
        assessment = [e for kind,e in active if kind=="assessment" and e['event_id'] not in invalid]
        selection = [e for kind,e in active if kind=="selection"]
        by_delivery = defaultdict(list)
        for event in assessment:
            by_delivery[event.get('delivery_id')].append(event)
        if any(len(group)>1 for group in by_delivery.values()) or len(selection)>1:
            issues.append(f"ambiguous effective events: {attempt}")
            bad_attempts.add(attempt)
            continue
        if any(e['event_id'] in invalid for e in selection):
            bad_attempts.add(attempt); continue
        if selection: effective_selections[attempt] = selection[0]
        local_rows = []
        for event in assessment:
            if event['event_id'] in invalid: continue
            try: local_rows.append(reconcile(selection[0], event) if selection else event)
            except ValueError as error:
                issues.append(f"{attempt}: {error}"); bad_attempts.add(attempt)
        if attempt in bad_attempts: continue
        if local_rows:
            assessed.extend(local_rows)
            if not selection: orphan_assessments.append(attempt)
        elif selection or assessment:
            selections_only.append(attempt)
    # Attribution must agree across deliveries even in an assessment-only log.
    for field in ('requested_model', 'requested_effort', 'task_family'):
        values = defaultdict(set)
        for row in assessed:
            if row.get(field) is not None: values[row['attempt_id']].add(row[field])
        for attempt, found in values.items():
            if len(found)>1:
                bad_attempts.add(attempt); issues.append(f"conflicting delivery metadata: {attempt}: {field}")
    assessed = [r for r in assessed if r['attempt_id'] not in bad_attempts]
    requested, families, cells = defaultdict(list), defaultdict(list), defaultdict(list)
    for row in assessed:
        label = f"{row.get('requested_model') or 'UNKNOWN'} / {row.get('requested_effort') or 'UNKNOWN'}"
        family = row.get("task_family") or "UNKNOWN"
        requested[label].append(row)
        families[family].append(row)
        cells[(label, family)].append(row)
    shared_ids = {eid for eid in events if "shared-log" in locations[eid]}
    spool_only = {eid for eid in events if "local-spool" in locations[eid] and eid not in shared_ids}
    followups = summarize_followups(events, roles, superseded, bad_attempts, issues, invalid)
    reassessed = []
    for row in assessed:
        if row["event"] == "correction":
            original = events[row["supersedes_event_id"]]
            while original["event"] == "correction":
                original = events[original["supersedes_event_id"]]
            reassessed.append(dict(attempt_id=row["attempt_id"], delivery_id=row.get('delivery_id'),
                                   delivered_subject=row.get('delivered_subject'), original_event_id=original["event_id"],
                                   current_event_id=row["event_id"], rubric_version=rubric_for(row),
                                   original_validation_status='INVALID' if original['event_id'] in invalid else 'VALID',
                                   original_assessment=original["assessment"] if original['event_id'] not in invalid else None,
                                   current_assessment=row["assessment"]))
    attempt_rows = []
    known_attempts = set(declared_assignment_attempts)
    for event in correction_variants:
        target = event.get('supersedes_event_id')
        inherited = roles.get(target) if (isinstance(target, str) and target in events
                    and events[target]['attempt_id'] == event['attempt_id']) else None
        # A known finding correction is not assignment evidence, even when its
        # event ID conflicts. Unknown ancestry remains a quarantined candidate.
        if inherited != 'followup_finding':
            known_attempts.add(event['attempt_id'])
    for attempt in sorted(known_attempts):
        active = [e for kind,e in groups.get(attempt, []) if e['event_id'] not in invalid and kind in ('selection','assessment')]
        rows = [r for r in assessed if r['attempt_id']==attempt]
        quarantined = attempt in bad_attempts or not active
        outcomes = {e.get('outcome') for e in active if e.get('outcome') in OUTCOMES}
        settled = outcomes-{'pending'}
        outcome = 'QUARANTINED' if quarantined else next(iter(settled)) if len(settled)==1 else 'MULTIPLE_DELIVERY_OUTCOMES' if settled else 'pending' if outcomes else 'UNKNOWN'
        metadata = effective_selections.get(attempt) or (rows[0] if rows else (active[0] if active else {}))
        route = 'UNKNOWN / UNKNOWN' if quarantined else f"{metadata.get('requested_model') or 'UNKNOWN'} / {metadata.get('requested_effort') or 'UNKNOWN'}"
        attempt_rows.append(dict(attempt_id=attempt, requested_route=route, outcome=outcome,
                                 recorded_outcomes=sorted(outcomes), assessment_status='quarantined' if quarantined else 'assessed' if rows else 'unassessed',
                                 assessed_deliveries=len(rows)))
    route_attempts = defaultdict(list)
    for row in attempt_rows: route_attempts[row['requested_route']].append(row)
    effective = [dict(attempt_id=r['attempt_id'], event_id=r['event_id'], delivery_id=r.get('delivery_id'),
                      delivered_subject=r.get('delivered_subject'), prior_delivery_id=r.get('prior_delivery_id'),
                      delivery_stage=(r.get('verification') or {}).get('delivery_stage'),
                      delivery_binding='EXPLICIT_PINNED_SUBJECT' if r.get('delivery_id') else 'LEGACY_UNKNOWN',
                      assessment=r['assessment']) for r in assessed]
    legacy_ids = sorted(eid for eid,e in events.items() if e['schema_version']==V2 and
                        (e.get('subject_kind') is None or roles.get(eid)=='assessment' and e.get('delivery_id') is None))
    legacy_unpinned = []
    for eid,event in events.items():
        if event['schema_version'] != V1 or eid in invalid or eid not in roles: continue
        count = sum(not legacy_reference_shape(ref) for field in ('task_input_refs','evidence_refs') for ref in event.get(field, []))
        if count: legacy_unpinned.append(dict(event_id=eid, references=count))
    return dict(schema="loom.delegation-analysis.v3", status="DESCRIPTIVE_ONLY",
                subject_scope="SUBAGENT_ONLY",
                compatibility=dict(allow_legacy_v2=allow_legacy_v2, policy=LEGACY_POLICY if allow_legacy_v2 else 'STRICT_V2',
                                   legacy_v2_event_ids=legacy_ids, legacy_v1_missing_fields='HISTORICAL_UNSPECIFIED',
                                   legacy_v1_reference_policy='PATH_ONLY_OR_NULL_SHA_UNBOUND',
                                   legacy_v1_unpinned_references=legacy_unpinned,
                                   legacy_v1_verification_text='STRING_OR_STRING_LIST_NO_REWRITE'),
                v2_missing_subject_kind=sum(e["schema_version"] == V2 and e.get("subject_kind") is None
                                            for e in events.values()),
                sources=sources, raw_rows=raw_count, unique_event_ids=len(events),
                duplicate_rows_ignoring_recorded_at=duplicate_count,
                correction_events=sum(e["event"]=="correction" for e in events.values()),
                superseded_events=len(superseded), spool_only_event_ids=sorted(spool_only),
                legacy_grade_aliases=LEGACY_ALIASES,
                followup_findings=followups, reassessed_attempts=reassessed,
                excluded_attempts=sorted(bad_attempts), issues=issues, record_validation_issues=validation_issues,
                quarantined_event_ids=sorted(invalid),
                orphan_finding_attempt_ids=sorted({e['attempt_id'] for e in events.values()}-known_attempts),
                unassessed_attempts=selections_only, assessment_without_selection=orphan_assessments,
                attempt_summary=attempt_summary(attempt_rows), attempt_records=attempt_rows,
                assessed_summary=summarize_rows(assessed), effective_assessments=effective,
                by_requested_route={k:dict(attempt_summary=attempt_summary(route_attempts[k]),
                                          assessed_summary=summarize_rows(requested.get(k, []))) for k in sorted(route_attempts.keys()|requested.keys())},
                task_families={k:len(v) for k,v in sorted(families.items())},
                route_family_cells=[dict(requested_route=k[0],task_family=k[1],**summarize_rows(v)) for k,v in sorted(cells.items())],
                limitations=["No causal model ranking or cost/latency comparison.",
                             "Historical invalid records remain diagnosed even if a valid same-subject correction is effective.",
                             "Delivery and evidence references are structurally pinned declarations, not reopened or authenticated by analyze.",
                             "Multiple delivery outcomes are not an inferred final attempt outcome.",
                             "Different subjective rubric versions are never pooled or rescaled.",
                             "Follow-up attribution is recorded judgment, not automatically proven causation.",
                             "Requested route is not confirmed runtime identity.",
                             "Parent labels may be reused across sessions; they are not independent-task counts.",
                             "A top subjective grade means no defect found within checked scope, not defect absence.",
                             "Historical task-family labels are preserved, not retrospectively normalized.",
                             "Missing records and unknown telemetry are not zero or failure."])


def safe_relative(path):
    require(isinstance(path, str) and bool(path) and "\\" not in path, "use nonempty POSIX relative paths")
    parts = PurePosixPath(path)
    require(not parts.is_absolute() and ".." not in parts.parts and ":" not in path, "unsafe relative path")
    require(parts.as_posix()==path and path!=".", "noncanonical relative path")
    return path


def scope_check(check):
    before, after = (strict_json(pinned(check[key])) for key in ("before", "after"))
    require(isinstance(before, dict) and isinstance(after, dict), 'scope snapshots must be objects')
    require(before.get("root")==after.get("root") and before.get("root"), "snapshot roots differ or missing")
    require(before.get("scope")==after.get("scope") and before.get("scope"), "snapshot scopes differ or missing")
    b, a = before["files"], after["files"]
    require(isinstance(b,dict) and isinstance(a,dict) and bool(b or a), "empty scope inventory")
    for mapping in (b,a):
        for path, value in mapping.items():
            safe_relative(path)
            require(value is None or (isinstance(value,str) and HASH.fullmatch(value)), "invalid inventory hash")
    allowed = check["allowed_paths"]
    require(isinstance(allowed,list) and len(allowed)==len(set(allowed)), "invalid allowed path list")
    for path in allowed:
        safe_relative(path)
    changed = sorted(k for k in b.keys() | a.keys() if b.get(k)!=a.get(k))
    outside = sorted(set(changed)-set(allowed))
    return not outside, dict(changed_paths=changed,outside_allowed=outside,
                             inventory_scope=before["scope"], completeness_proven=False)


def automatic(check):
    method = check["method"]
    require(type(check.get("required")) is bool, "check.required must be boolean")
    if method=="file_sha256":
        pinned(check["artifact"])
        return True, "Exact bytes match; content quality is not checked."
    if method=="json_equal":
        obj = strict_json(pinned(check["artifact"]))
        query = check["query"]
        require(isinstance(query,list) and bool(query), "JSON query must be a nonempty key/index list")
        for key in query:
            require((isinstance(obj,dict) and isinstance(key,str)) or
                    (isinstance(obj,list) and type(key) is int and key >= 0),
                    "JSON query requires an object key or nonnegative array index")
            obj = obj[key]
        require("equals" in check, "missing expected JSON value")
        return canonical(obj)==canonical(check["equals"]), "Pinned receipt field comparison, not execution or independent attestation."
    if method=="snapshot_scope":
        return scope_check(check)
    raise ValueError(f"unsupported automatic method: {method}")


def score(card):
    require(isinstance(card, dict), "scorecard must be object")
    require(card.get("schema")=="loom.delegation-scorecard.v1", "unsupported scorecard schema")
    for key in ("attempt_id","role","delivery_stage","scope"):
        require(isinstance(card.get(key),str) and card[key], f"missing {key}")
    require(type(card.get("planned_before_work")) is bool, "planned_before_work must be boolean")
    checks = card.get("checks")
    require(isinstance(checks,list) and bool(checks), "scorecard needs at least one named automatic check")
    ids, results = set(), []
    for check in checks:
        require(isinstance(check, dict), "check must be object")
        cid = check.get("id")
        require(isinstance(cid,str) and cid and cid not in ids, "missing or duplicate check ID")
        ids.add(cid)
        require(type(check.get("required")) is bool, "check.required must be boolean")
        try:
            passed, detail = automatic(check)
            status = "PASS" if passed else "FAIL"
        except (ValueError,OSError,KeyError,IndexError,TypeError) as error:
            status, detail = "BLOCKED", str(error)
        results.append(dict(id=cid,method=check.get("method"),required=check["required"],status=status,detail=detail))
    judgments = card.get("judgments",[])
    require(isinstance(judgments,list), "judgments must be a list")
    jids, jresults = set(), []
    for judgment in judgments:
        require(isinstance(judgment, dict), "judgment must be object")
        jid = judgment.get("id")
        require(isinstance(jid,str) and jid and jid not in jids, "missing or duplicate judgment ID")
        jids.add(jid)
        require(judgment.get("status") in ("PASS","FAIL","UNASSESSED"), "invalid judgment status")
        require(judgment.get("grader_kind") in ("primary_agent","other_agent","human","not_assigned"), "invalid grader kind")
        status = judgment["status"]
        require(isinstance(judgment.get("criterion"),str) and judgment["criterion"], "missing judgment criterion")
        if status!="UNASSESSED":
            require(judgment["grader_kind"]!="not_assigned" and nonempty(judgment.get("rationale")) and
                    isinstance(judgment.get("evidence_refs"), list) and bool(judgment['evidence_refs']), "judgment lacks attribution/evidence")
            for ref in judgment["evidence_refs"]:
                pinned(ref)
        jresults.append(judgment)
    required = [r for r in results if r["required"]]
    gate = "NOT_ASSESSED" if not required else "FAIL" if any(r["status"]=="FAIL" for r in required) else "BLOCKED" if any(r["status"]=="BLOCKED" for r in required) else "PASS"
    return dict(schema="loom.delegation-score.v1",attempt_id=card["attempt_id"],role=card["role"],
                delivery_stage=card["delivery_stage"],scope=card["scope"],
                planned_before_work=card["planned_before_work"], planning_time_independently_verified=False,
                automatic_gate=gate, automatic_checks=results,
                automatic_counts=dict(Counter(r["status"] for r in results)),
                recorded_judgments=jresults, judgment_counts=dict(Counter(r["status"] for r in jresults)),
                overall_quality_score=None, independence_verified=False,
                limitations=["Named automatic evidence checks only; no checks are executed by score.",
                             "Judgments remain attributed claims; pin validity does not verify their rationale.",
                             "No semantic completeness, conformance, independent acceptance or model-selection authority."])


def snapshot_inputs(inputs, out_dir):
    """Capture already-pinned logs without modifying them or overwriting output."""
    require(isinstance(inputs, list) and bool(inputs), "inputs must be a nonempty pinned list")
    captured = [(ref, pinned(ref)) for ref in inputs]
    destination = Path(out_dir).resolve()
    # Validate all source pins before creating the exclusive directory. A partial
    # output on I/O failure remains for diagnosis, never masquerades as complete.
    destination.mkdir(parents=True, exist_ok=False)
    directory = destination/'snapshots'; directory.mkdir()
    manifest = []
    for index, (ref, data) in enumerate(captured):
        path = directory/f'{index:04d}-{digest(data)}.jsonl'
        with path.open('xb') as handle: handle.write(data)
        manifest.append(dict(path=str(path), sha256=digest(data), origin=ref.get('origin', 'unspecified'),
                             original_path=ref['path']))
    tool = destination/'delegation_metrics.py'
    tool_data = Path(__file__).read_bytes()
    with tool.open('xb') as handle: handle.write(tool_data)
    manifest_path = destination/'inputs.json'
    manifest_data = (json.dumps(manifest, indent=2)+'\n').encode()
    with manifest_path.open('xb') as handle: handle.write(manifest_data)
    report = dict(status='SNAPSHOT_CREATED', input_manifest=dict(path=str(manifest_path), sha256=digest(manifest_data)),
                  captured_tool=dict(path=str(tool), sha256=digest(tool_data)), sources=manifest,
                  source_logs_modified=False, origin_authenticated=False)
    with (destination/'snapshot-report.json').open('x', encoding='utf-8') as handle:
        json.dump(report, handle, indent=2); handle.write('\n')
    return report


def main(argv=None):
    parser=argparse.ArgumentParser(description=__doc__)
    sub=parser.add_subparsers(dest="command",required=True)
    for name in ("analyze","score"):
        p=sub.add_parser(name)
        p.add_argument("input",type=Path,help="pinned input-list JSON or scorecard JSON")
        p.add_argument("--out",type=Path,help="new output only; existing files are never overwritten")
        if name == 'analyze':
            p.add_argument('--allow-legacy-v2', action='store_true', help='explicitly admit preexisting unbound/unlabeled v2 records')
    p = sub.add_parser('snapshot')
    p.add_argument('input', type=Path, help='pinned input-list JSON')
    p.add_argument('--out-dir', type=Path, required=True, help='new exclusive external directory')
    args=parser.parse_args(argv)
    try:
        input_bytes=args.input.read_bytes()
        value=strict_json(input_bytes)
        if args.command == 'snapshot':
            result = snapshot_inputs(value, args.out_dir)
        else:
            result=analyze(value, allow_legacy_v2=args.allow_legacy_v2) if args.command=="analyze" else score(value)
        result["input_sha256"]=digest(input_bytes)
        result["tool_sha256"]=digest(Path(__file__).read_bytes())
        text=json.dumps(result,indent=2,ensure_ascii=False,allow_nan=False)+"\n"
        if getattr(args, 'out', None):
            with args.out.open("x",encoding="utf-8",newline="\n") as handle:
                handle.write(text)
        else:
            print(text,end="")
        if args.command=="analyze":
            return 1 if result["issues"] else 0
        if args.command=='snapshot':
            return 0
        return 0 if result["automatic_gate"]=="PASS" else 1
    except (ValueError,OSError,KeyError,TypeError) as error:
        print(json.dumps(dict(status="REJECTED",error=str(error))),file=sys.stderr)
        return 2


if __name__=="__main__":
    sys.exit(main())
