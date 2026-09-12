#!/usr/bin/env python3
"""Reproduce proposed successor adoption tables, never adopt or mutate Git.

The legacy v0.3.2 verifier/parser stay untouched. Default mode verifies exact
bytes; --emit writes only generated tables under the explicit proposal root.
"""
from __future__ import annotations
import argparse
import csv
import hashlib
import io
import json
import re
from pathlib import Path

VERSION = "0.4.0-draft.3"
PARSER = "loom-requirement-sections-v2"
SPEC = f"docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v{VERSION}.md"
BASE = "docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md"
LEGACY = "docs/spec/LOOM_TARGET_REQUIREMENT_DIGESTS_v0.3.2.tsv"
PRIOR = "docs/audits/LANGUAGE_COMPILER_CONFORMANCE_MATRIX.tsv"
PROFILE = "docs/spec/LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.3-draft.1.tsv"
GATES = "docs/roadmaps/LOOM_DEVELOPMENT_GATE_REGISTRY_v0.3-draft.1.tsv"
ROADMAP = "docs/roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.3-draft.1.md"
RESTORE = "docs/roadmaps/LOOM_PRIMITIVE_RESTORATION_MATRIX_v0.2-draft.1.md"
OLD_RESTORE = "docs/roadmaps/LOOM_PRIMITIVE_RESTORATION_MATRIX_v0.1.md"
DIGEST = f"docs/spec/LOOM_TARGET_REQUIREMENT_DIGESTS_v{VERSION}.tsv"
CHANGE = f"docs/audits/LOOM_REQUIREMENT_CHANGE_MANIFEST_v0.3.2_to_v{VERSION}.tsv"
MIGRATE = f"docs/audits/LOOM_CONFORMANCE_MIGRATION_v{VERSION}.tsv"
EXPECTED_SPEC_SHA = "f85cdb6563cc94d6d1602702c206de25887e31fe7646dbb7b300328eaea5c03d"

# Explicit package versions preserve prior proposal verification. No latest-file discovery.
PACKAGES = {
    VERSION: ("0.3-draft.1", "0.2-draft.1", EXPECTED_SPEC_SHA),
    "0.4.0-draft.4": ("0.3-draft.2", "0.2-draft.2", "d5f21ea38dbf1357453bca465a64bec29198e1cb76ef8f07c9dfdb175867498e"),
    "0.4.0-draft.5": ("0.3-draft.3", "0.2-draft.3", "8edcf5785f056e4a737f7304f11d809e04a130d9194738047f769259265af47b"),
}

def package_paths(version: str) -> dict[str, str]:
    if version not in PACKAGES:
        raise ValueError(f"unsupported proposal version: {version}")
    companion, restoration, digest = PACKAGES[version]
    return dict(
        spec=f"docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v{version}.md",
        profile=f"docs/spec/LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v{companion}.tsv",
        gates=f"docs/roadmaps/LOOM_DEVELOPMENT_GATE_REGISTRY_v{companion}.tsv",
        roadmap=f"docs/roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v{companion}.md",
        restore=f"docs/roadmaps/LOOM_PRIMITIVE_RESTORATION_MATRIX_v{restoration}.md",
        digest=f"docs/spec/LOOM_TARGET_REQUIREMENT_DIGESTS_v{version}.tsv",
        change=f"docs/audits/LOOM_REQUIREMENT_CHANGE_MANIFEST_v0.3.2_to_v{version}.tsv",
        migrate=f"docs/audits/LOOM_CONFORMANCE_MIGRATION_v{version}.tsv",
        expected_spec_sha=digest,
    )

def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()

def sections(text: str) -> dict[str, dict[str, str | int]]:
    result = {}
    active = None
    body = []
    fence = None

    def finish():
        nonlocal active, body
        if active:
            if active in result:
                raise ValueError(f"duplicate requirement: {active}")
            canonical = "\n".join(re.sub(r"[ \t]+$", "", s) for s in body).rstrip("\n") + "\n"
            raw = canonical.encode("utf-8")
            result[active] = {"title": body[0].split(" — ", 1)[1],
                              "canonical": canonical, "sha256": sha(raw), "bytes": len(raw)}
            active = None
            body = []

    for line in text.replace("\r\n", "\n").replace("\r", "\n").split("\n"):
        fm = re.match(r"^ {0,3}(" + chr(96) + r"{3,}|~{3,})(.*)$", line)
        if fence:
            if active:
                body.append(line)
            if fm and fm[1][0] == fence[0] and len(fm[1]) >= fence[1] and not fm[2].strip():
                fence = None
            continue
        if fm and not (fm[1][0] == chr(96) and chr(96) in fm[2]):
            fence = (fm[1][0], len(fm[1]))
            if active:
                body.append(line)
            continue
        if re.match(r"^#{1,3} ", line):
            finish()
            rm = re.match(r"^### (TARGET-[A-Z]+-\d+) — (.+)$", line)
            if rm:
                active = rm[1]
        if active:
            body.append(line)
    if fence:
        raise ValueError("unclosed code fence")
    finish()
    return result

def lint_reserved_headings(text: str):
    """Separate authoring lint; the frozen v2 sections parser is not changed."""
    fence = None
    for number, line in enumerate(text.replace("\r\n", "\n").replace("\r", "\n").split("\n"), 1):
        fm = re.match(r"^ {0,3}(`{3,}|~{3,})(.*)$", line)
        if fence:
            if fm and fm[1][0] == fence[0] and len(fm[1]) >= fence[1] and not fm[2].strip():
                fence = None
            continue
        if fm and not (fm[1][0] == chr(96) and chr(96) in fm[2]):
            fence = (fm[1][0], len(fm[1]))
            continue
        if line.startswith("### TARGET-") and not re.fullmatch(r"### TARGET-[A-Z]+-\d+ — .+", line):
            raise ValueError(f"malformed reserved requirement heading at line {number}")
    if fence:
        raise ValueError("unclosed code fence")

def inventory_summary(tables: dict[str, bytes], version: str) -> str:
    rows = read_table(tables[package_paths(version)["change"]], "change", version)
    counts = {kind: sum(r["text_disposition"] == kind for r in rows.values())
              for kind in ("RETAINED_TEXT", "REVISED_TEXT", "ADDED")}
    return ("<!-- CURRENT-INVENTORY-SUMMARY:BEGIN -->\n"
            f"Generated current comparison: **{len(rows)} requirements**; versus v0.3.2, "
            f"**{counts['RETAINED_TEXT']} retained text**, **{counts['REVISED_TEXT']} revised text**, "
            f"**{counts['ADDED']} added**.\n\n"
            "Retained text does not imply retained applicability or transferable conformance. "
            "The versioned change manifest and migration table are authoritative for this inventory.\n"
            "<!-- CURRENT-INVENTORY-SUMMARY:END -->")

def validate_current_inventory(text: str, tables: dict[str, bytes], version: str):
    start, end = "<!-- CURRENT-INVENTORY-SUMMARY:BEGIN -->", "<!-- CURRENT-INVENTORY-SUMMARY:END -->"
    if text.count(start) != 1 or text.count(end) != 1:
        raise ValueError("missing/duplicate current inventory summary")
    actual = text[text.index(start):text.index(end) + len(end)]
    if actual != inventory_summary(tables, version):
        raise ValueError("stale current inventory summary")
    if "| Requirement | Text versus v0.3.2 |" in text:
        raise ValueError("duplicate manual current requirement inventory")

def required_claim_evidence(claim: str, capabilities=frozenset()) -> set[str]:
    """Necessary documentary examples, NOT a complete acceptance/approval engine."""
    supported = {"Foundation", "PublicLanguage", "DynamicModels",
                 "GenericRecursionScheme", "ConcreteRecursionScheme"}
    if claim not in supported or set(capabilities) - {"DynamicModels", "ImportedAuthority"}:
        raise ValueError("unknown claim or capability")
    result = {"conformance", "capacity", "owner-decision"}
    if claim == "PublicLanguage":
        result.add("local-static-algebra")
    if claim == "DynamicModels" or "DynamicModels" in capabilities:
        result.add("dynamic-complete-lifecycle")
    if "ImportedAuthority" in capabilities:
        result.add("global-imported-authority")
    if claim == "GenericRecursionScheme":
        result.add("W7-FCON")
    return result

def missing_claim_evidence(claim: str, capabilities, binding: tuple[str, ...], evidence: dict) -> set[str]:
    """Each evidence value binds (claim, workload, inputs, policy/threshold, owner ID).
    An empty result only passes these necessary examples; it never grants approval.
    """
    if len(binding) != 5 or not all(binding) or binding[0] != claim:
        raise ValueError("incomplete claim binding")
    return {kind for kind in required_claim_evidence(claim, capabilities)
            if evidence.get(kind) != binding}

def ancestors(gates: dict, gate: str) -> set[str]:
    found, pending = set(), [gate]
    while pending:
        current = pending.pop()
        deps = gates[current]["prerequisites"]
        for dependency in ([] if deps == "none" else deps.split(";")):
            if dependency not in found:
                found.add(dependency)
                pending.append(dependency)
    return found

def validate_scope_routing(profiles: dict, gates: dict, text: str, roadmap: str, restore: str):
    for gate in ("W2-GEN", "W2-PREVIEW", "W4-DYN"):
        if gate not in gates or "W2-ALG" not in ancestors(gates, gate):
            raise ValueError(f"missing positive local algebra prerequisite: {gate}")
    for key in ("TARGET-ALG-001", "TARGET-ALG-002", "TARGET-ALG-003", "TARGET-GEN-005", "TARGET-ALG-004"):
        row = profiles[key]
        if (row["first_roadmap_gate"] != "W2-ALG" or "PublicLanguage" not in row["primary_profile"].split(";")
                or "W2-PREVIEW" not in row["evidence_gates"].split(";")):
            raise ValueError(f"local static algebra routing mismatch: {key}")
    for key in ("TARGET-GEN-005", "TARGET-ALG-004", "TARGET-REP-005"):
        if "W4-DYN" not in profiles[key]["evidence_gates"].split(";"):
            raise ValueError(f"dynamic capability evidence missing: {key}")
    forbidden = {"W4-MG-BRIDGE", "W4-LI1", "W4-LI2", "W4-LI3"}
    for gate in ("W2-ALG", "W2-PREVIEW", "W4-DYN"):
        if ancestors(gates, gate) & forbidden:
            raise ValueError(f"local capability pulls global/imported authority: {gate}")
    if "W4-DYN" in ancestors(gates, "W2-PREVIEW"):
        raise ValueError("Public Language unconditionally requires dictionaries")
    if "W2-ALG" in ancestors(gates, "W1-FND"):
        raise ValueError("Foundation unconditionally requires full local algebra")
    if not {"W2-ALG", "W2-AVS"} <= ancestors(gates, "W5-RAT"):
        raise ValueError("Rational local carrier/model prerequisites missing")
    for key, gate in {"TARGET-MOD-005": "W0-A", "TARGET-PIPE-004": "W0-E", "TARGET-GEN-007": "W0-E"}.items():
        if profiles[key]["first_roadmap_gate"] != gate:
            raise ValueError(f"late first-consumer routing: {key}")
    if profiles["TARGET-GEN-007"]["applicability"] != "BASELINE":
        raise ValueError("specialization identity baseline hidden by optional sharing")
    if "W1-FND" not in profiles["TARGET-RT-009"]["evidence_gates"].split(";"):
        raise ValueError("Foundation ABI evidence missing")
    if "not a complete acceptance algorithm" not in roadmap:
        raise ValueError("roadmap overclaims gate graph acceptance")
    if not all(word in text for word in ("Dynamic Model Capability", "local static algebra")):
        raise ValueError("target static/dynamic scope declaration missing")
    if not all(word in restore for word in ("W2-ALG", "W4-DYN")):
        raise ValueError("restoration scope reconciliation missing")

# Explicit documentary table schemas. These do not alter requirement-parser v2.
# Profile names/triggers and historical notes are text, not invented closed enums.
APPLICABILITY = frozenset({"BASELINE", "BASELINE_AND_CONDITIONAL", "CONDITIONAL", "MIGRATION"})
GATE_KINDS = frozenset({"ATOMIC_MIGRATION", "BASELINE_REVALIDATION", "CONDITIONAL",
    "CROSS_CUTTING", "DECISION", "DIAGNOSIS", "DOCUMENT", "EXISTING_LANE",
    "EXTENDED_PROFILE", "IMPLEMENTATION", "INTEGRATION", "OWNER_DECISION",
    "RELEASE_CLAIM", "SEPARATE_SUBPROFILE"})
TEXT_DISPOSITIONS = frozenset({"ADDED", "RETAINED_TEXT", "REVISED_TEXT"})
PROFILE_DISPOSITIONS = frozenset({"RETAINED_PROFILE_FIELDS", "REVISED_ROUTING_OR_APPLICABILITY"})
PROFILE_DELTA_COLUMNS = ("previous_profile_version", "profile_disposition",
                         "changed_profile_fields", "previous_profile_sha256")

def table_schema(kind: str, version: str) -> dict:
    if kind in {"legacy", "prior"}:
        if version != "0.3.2":
            raise ValueError("unsupported historical table schema version")
    else:
        package_paths(version)  # no inferred/latest schema
    columns, optional, enums = (), set(), {}
    if kind == "profile":
        columns = ("specification_version", "requirement_id", "title", "primary_profile",
                   "applicability", "trigger", "first_roadmap_gate", "evidence_gates", "status")
        enums = {"specification_version": {version}, "applicability": APPLICABILITY,
                 "status": {"PROPOSED_NOT_ADOPTED"}}
    elif kind == "gates":
        columns = ("gate_id", "prerequisites", "kind", "exit_contract")
        enums = {"kind": GATE_KINDS}
    elif kind == "legacy":
        columns = ("specification_version", "requirement_id", "title", "normative_text_sha256",
                   "canonical_utf8_bytes", "primary_profile", "first_roadmap_gate")
        enums = {"specification_version": {"0.3.2"}}
    elif kind == "prior":
        columns = ("specification_version", "requirement_id", "normative_text_sha256", "title",
                   "primary_profile", "first_roadmap_gate", "change_kind", "conformance_disposition",
                   "current_status", "evidence_commit", "source_evidence", "test_evidence", "notes")
        optional = {"evidence_commit", "source_evidence", "test_evidence", "notes"}
        enums = {"specification_version": {"0.3.2"}, "change_kind": {"ADDED", "MODIFIED", "UNCHANGED"},
                 "conformance_disposition": {"ADDED", "REVALIDATION_REQUIRED", "UNCHANGED_EVIDENCE_MAY_CARRY"}}
        # current_status carries historical labels; the v0.3.2 checker defines
        # no closed vocabulary for them. Preserve nonempty labels, not new enums.
    elif kind == "digest":
        columns = ("specification_version", "requirement_id", "title", "normative_text_sha256",
                   "canonical_utf8_bytes", "parser_schema", "specification_file_sha256",
                   "profile_map_sha256", "primary_profile", "first_roadmap_gate")
        enums = {"specification_version": {version}, "parser_schema": {PARSER}}
    elif kind == "change":
        columns = ("requirement_id", "old_specification_version", "new_specification_version",
                   "text_disposition", "legacy_manifest_sha256", "old_text_compared_with_v2_sha256",
                   "new_normative_text_sha256", "comparison_parser", "interpretation_disposition",
                   "evidence_transfer")
        optional = {"legacy_manifest_sha256", "old_text_compared_with_v2_sha256"}
        enums = {"old_specification_version": {"0.3.2"}, "new_specification_version": {version},
                 "text_disposition": TEXT_DISPOSITIONS, "comparison_parser": {PARSER},
                 "interpretation_disposition": {"AFFECTED_SCOPE_REVIEW_REQUIRED"},
                 "evidence_transfer": {"NOT_AUTOMATIC"}}
    elif kind == "migrate":
        columns = ("specification_version", "requirement_id", "normative_text_sha256", "text_disposition",
                   "applicability", "trigger", "evidence_gates", "prior_recorded_status",
                   "prior_evidence_commit", "prior_source_evidence", "prior_test_evidence",
                   "migration_status", "evidence_transfer_decision", "reason")
        optional = {"prior_evidence_commit", "prior_source_evidence", "prior_test_evidence"}
        enums = {"specification_version": {version}, "text_disposition": TEXT_DISPOSITIONS,
                 "applicability": APPLICABILITY, "migration_status": {"REVALIDATION_REQUIRED"},
                 "evidence_transfer_decision": {"PENDING_OWNER_REVIEW"}}
    else:
        raise ValueError(f"unknown table schema: {kind}")
    if kind in {"change", "migrate"} and version == "0.4.0-draft.5":
        columns += PROFILE_DELTA_COLUMNS
        optional.add("changed_profile_fields")
        enums.update(previous_profile_version={"0.4.0-draft.4"}, profile_disposition=PROFILE_DISPOSITIONS)
    return dict(name=f"{kind}/{version}", columns=columns, optional=optional, enums=enums)

def read_tsv(raw: bytes, key: str, *, schema: dict | None = None) -> dict[str, dict[str, str]]:
    """Validate headers/widths before dictionary construction; never overwrite a column."""
    try:
        reader = csv.reader(io.StringIO(raw.decode("utf-8"), newline=""), delimiter="\t", strict=True)
        header = next(reader, None)
        if not header or any(not name.strip() for name in header):
            raise ValueError("missing/empty TSV header")
        if len(header) != len(set(header)):
            raise ValueError("duplicate TSV header")
        if key not in header:
            raise ValueError(f"missing required TSV column: {key}")
        if schema:
            expected = set(schema["columns"])
            if expected - set(header):
                raise ValueError(f"missing required TSV columns for {schema['name']}: {sorted(expected - set(header))}")
            if set(header) - expected:
                raise ValueError(f"undeclared TSV columns for {schema['name']}: {sorted(set(header) - expected)}")
        out = {}
        for number, cells in enumerate(reader, 2):
            if len(cells) != len(header):
                raise ValueError(f"TSV row width mismatch at line {number}")
            row = dict(zip(header, cells))
            required = set(header) - schema["optional"] if schema else {key}
            if any(not row[column].strip() for column in required):
                raise ValueError(f"missing required TSV cell at line {number}")
            if schema:
                for column, values in schema["enums"].items():
                    if row[column] not in values:
                        raise ValueError(f"invalid TSV enum {column} at line {number}: {row[column]!r}")
            if row[key] in out:
                raise ValueError(f"duplicate table key: {key}")
            out[row[key]] = row
        return out
    except (csv.Error, UnicodeError) as exc:
        raise ValueError(f"malformed TSV encoding/quoting: {exc}") from exc

def read_table(raw: bytes, kind: str, version: str) -> dict[str, dict[str, str]]:
    return read_tsv(raw, "gate_id" if kind == "gates" else "requirement_id",
                    schema=table_schema(kind, version))

def tsv(columns: list[str], rows: list[dict]) -> bytes:
    stream = io.StringIO(newline="")
    writer = csv.DictWriter(stream, fieldnames=columns, delimiter="\t", lineterminator="\n")
    writer.writeheader()
    writer.writerows(rows)
    return stream.getvalue().encode("utf-8")

def validate_profiles(reqs: dict, profiles: dict, gates: dict, version: str = VERSION):
    if not reqs or set(reqs) != set(profiles):
        raise ValueError("requirement/profile coverage mismatch")
    for key, row in profiles.items():
        if row["specification_version"] != version or row["title"] != reqs[key]["title"]:
            raise ValueError(f"profile version/title mismatch: {key}")
        if row["status"] != "PROPOSED_NOT_ADOPTED" or not row["trigger"]:
            raise ValueError(f"invalid profile disposition: {key}")
        refs = [row["first_roadmap_gate"], *row["evidence_gates"].split(";")]
        if any(ref not in gates for ref in refs):
            raise ValueError(f"undefined profile gate: {key}")
    indegree = {g: 0 for g in gates}
    children = {g: [] for g in gates}
    for gate, row in gates.items():
        deps = [] if row["prerequisites"] == "none" else row["prerequisites"].split(";")
        if len(set(deps)) != len(deps) or any(d not in gates for d in deps):
            raise ValueError(f"invalid prerequisites: {gate}")
        for dep in deps:
            children[dep].append(gate)
            indegree[gate] += 1
    ready = sorted(g for g in gates if not indegree[g])
    done = 0
    while ready:
        node = ready.pop()
        done += 1
        for child in sorted(children[node]):
            indegree[child] -= 1
            if not indegree[child]:
                ready.append(child)
    if done != len(gates):
        raise ValueError("cycle in roadmap gates")

def build_tables(spec: bytes, base: bytes, profile: bytes, gate_bytes: bytes,
                 legacy_bytes: bytes, prior_bytes: bytes, version: str = VERSION,
                 prior_profile_bytes: bytes | None = None) -> dict[str, bytes]:
    paths = package_paths(version)
    reqs = sections(spec.decode("utf-8"))
    old = sections(base.decode("utf-8"))
    profiles = read_table(profile, "profile", version)
    gates = read_table(gate_bytes, "gates", version)
    legacy = read_table(legacy_bytes, "legacy", "0.3.2")
    prior = read_table(prior_bytes, "prior", "0.3.2")
    validate_profiles(reqs, profiles, gates, version)
    prior_profiles = None
    if version == "0.4.0-draft.5":
        lint_reserved_headings(spec.decode("utf-8"))
        if prior_profile_bytes is None:
            raise ValueError("Draft.5 requires the exact prior profile input")
        prior_profiles = read_table(prior_profile_bytes, "profile", "0.4.0-draft.4")
        if set(prior_profiles) != set(profiles) or any(
                r["specification_version"] != "0.4.0-draft.4" for r in prior_profiles.values()):
            raise ValueError("prior profile coverage/version mismatch")
    if set(old) != set(legacy):
        raise ValueError("legacy manifest does not cover base target")
    if not set(old).issubset(reqs):
        raise ValueError("removed requirements need an explicit successor removal policy")
    digests, changes, migrations = [], [], []
    for key, item in reqs.items():
        p = profiles[key]
        disposition = ("ADDED" if key not in old else
                       "RETAINED_TEXT" if old[key]["canonical"] == item["canonical"] else "REVISED_TEXT")
        digests.append(dict(specification_version=version, requirement_id=key, title=item["title"],
            normative_text_sha256=item["sha256"], canonical_utf8_bytes=item["bytes"],
            parser_schema=PARSER, specification_file_sha256=sha(spec), profile_map_sha256=sha(profile),
            primary_profile=p["primary_profile"], first_roadmap_gate=p["first_roadmap_gate"]))
        changes.append(dict(requirement_id=key, old_specification_version="0.3.2",
            new_specification_version=version, text_disposition=disposition,
            legacy_manifest_sha256=legacy.get(key, {}).get("normative_text_sha256", ""),
            old_text_compared_with_v2_sha256=old.get(key, {}).get("sha256", ""),
            new_normative_text_sha256=item["sha256"], comparison_parser=PARSER,
            interpretation_disposition="AFFECTED_SCOPE_REVIEW_REQUIRED",
            evidence_transfer="NOT_AUTOMATIC"))
        prev = prior.get(key, {})
        migrations.append(dict(specification_version=version, requirement_id=key,
            normative_text_sha256=item["sha256"], text_disposition=disposition,
            applicability=p["applicability"], trigger=p["trigger"], evidence_gates=p["evidence_gates"],
            prior_recorded_status=prev.get("current_status", "NO_PRIOR_REQUIREMENT"),
            prior_evidence_commit=prev.get("evidence_commit", ""),
            prior_source_evidence=prev.get("source_evidence", ""),
            prior_test_evidence=prev.get("test_evidence", ""),
            migration_status="REVALIDATION_REQUIRED",
            evidence_transfer_decision="PENDING_OWNER_REVIEW",
            reason=("New requirement: define applicable tests and evidence." if disposition == "ADDED" else
                    "Changed general contracts/applicability may affect retained text; reconcile exact source, "
                    "tests and interpretation before any new-version claim. Historical evidence is preserved.")))
    if prior_profiles is not None:
        fields = ("primary_profile", "applicability", "trigger", "first_roadmap_gate", "evidence_gates")
        for change, migration in zip(changes, migrations):
            key = change["requirement_id"]
            changed = [f for f in fields if profiles[key][f] != prior_profiles[key][f]]
            comparison = dict(previous_profile_version="0.4.0-draft.4",
                profile_disposition="REVISED_ROUTING_OR_APPLICABILITY" if changed else "RETAINED_PROFILE_FIELDS",
                changed_profile_fields=";".join(changed), previous_profile_sha256=sha(prior_profile_bytes))
            change.update(comparison)
            migration.update(comparison)
    return {paths["digest"]: tsv(list(digests[0]), digests),
            paths["change"]: tsv(list(changes[0]), changes),
            paths["migrate"]: tsv(list(migrations[0]), migrations)}

def restoration_rows(text: str) -> list[str]:
    rows = []
    for line in text.splitlines():
        parts = line.split("|")
        if len(parts) in (10, 11) and parts[2].strip() in {
                "KERNEL_SEMANTIC", "RUNTIME_INTRINSIC", "DERIVED_SOURCE_FORM", "PURE_LOOM_LIBRARY",
                "MASTERGRAPH_THEORY", "OPTIMIZER_RECOGNIZED", "TARGET_SPECIFIC", "STATIC_ONLY",
                "RESEARCH_ONLY", "SUPERSEDED"}:
            rows.append(parts[1].strip())
    return rows

def verify_or_emit(tables: dict[str, bytes], proposal: Path, emit: bool, version: str | None = None):
    kinds = ({package_paths(version)[kind]: kind for kind in ("digest", "change", "migrate")}
             if version is not None else {})
    for path, expected in tables.items():
        target = proposal / path
        if version is not None:
            read_table(expected, kinds[path], version)
        if emit:
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(expected)
        else:
            actual = target.read_bytes()
            if version is not None:
                read_table(actual, kinds[path], version)
            if actual != expected:
                raise ValueError(f"generated postimage mismatch: {path}")

def run(repo: Path, proposal: Path, emit: bool, version: str = VERSION) -> dict:
    paths = package_paths(version)
    spec = (repo / paths['spec']).read_bytes()
    if sha(spec) != paths['expected_spec_sha']:
        raise ValueError("reviewed target file hash mismatch")
    if f"**Version:** {version}" not in spec.decode("utf-8"):
        raise ValueError("target version mismatch")
    args = [spec, (repo / BASE).read_bytes(), (proposal / paths['profile']).read_bytes(),
            (proposal / paths['gates']).read_bytes(), (repo / LEGACY).read_bytes(), (repo / PRIOR).read_bytes()]
    prior_profile = ((repo / package_paths("0.4.0-draft.4")["profile"]).read_bytes()
                     if version == "0.4.0-draft.5" else None)
    tables = build_tables(*args, version=version, prior_profile_bytes=prior_profile)
    if version == "0.4.0-draft.5":
        validate_current_inventory(spec.decode("utf-8"), tables, version)
    reqs = sections(spec.decode("utf-8"))
    if len(reqs) != 185:
        raise ValueError("expected exactly 185 requirements")
    refs = set(re.findall(r"\bTARGET-[A-Z]+-\d+\b", spec.decode("utf-8")))
    if refs - reqs.keys():
        raise ValueError("unresolved target reference")
    roadmap = (proposal / paths['roadmap']).read_text(encoding="utf-8")
    gates = read_table(args[3], "gates", version)
    for row in gates.values():
        rendering = "| " + " | ".join(row.values()) + " |"
        if rendering not in roadmap:
            raise ValueError(f"roadmap/registry mismatch: {row['gate_id']}")
    new_rows = restoration_rows((proposal / paths['restore']).read_text(encoding="utf-8"))
    old_rows = restoration_rows((repo / OLD_RESTORE).read_text(encoding="utf-8"))
    if new_rows != old_rows or len(new_rows) != 103:
        raise ValueError("restoration row preservation mismatch")
    if version == "0.4.0-draft.5":
        validate_scope_routing(read_table(args[2], "profile", version), gates, spec.decode("utf-8"), roadmap,
                               (proposal / paths['restore']).read_text(encoding="utf-8"))
    verify_or_emit(tables, proposal, emit, version)
    return {"state": "DOCUMENT_TABLES_VERIFIED", "not_adoption": True,
            "specification_version": version, "parser_schema": PARSER,
            "specification_sha256": sha(spec), "requirements": len(reqs),
            "gates": len(gates), "restoration_rows": len(new_rows),
            "generated_files": {p: sha(b) for p, b in tables.items()}}

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--repo", type=Path, required=True)
    p.add_argument("--proposal-root", type=Path)
    p.add_argument("--emit", action="store_true")
    p.add_argument("--version", choices=sorted(PACKAGES), default=VERSION,
                   help="Exact proposed package; default preserves Draft.3 verification.")
    a = p.parse_args()
    try:
        print(json.dumps(run(a.repo.resolve(), (a.proposal_root or a.repo).resolve(), a.emit, a.version),
                         indent=2, sort_keys=True))
    except (ValueError, OSError, KeyError) as exc:
        print(json.dumps({"state": "BLOCKED", "error": str(exc)}))
        return 1
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
