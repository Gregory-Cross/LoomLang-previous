#!/usr/bin/env python3
"""Verify the installed Loom v0.3.2 authority package.

Usage:
    python tools/verify_loom_authority_package.py --repo <repository-root>
"""
from __future__ import annotations

import argparse
import csv
import hashlib
import re
import sys
from pathlib import Path

TARGET_REL = Path("docs/spec/LOOM_LANGUAGE_COMPILER_TARGET_SPEC_v0.3.2.md")
ROADMAP_REL = Path("docs/roadmaps/LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP_v0.2.2.md")
PROFILE_REL = Path("docs/spec/LOOM_TARGET_REQUIREMENT_PROFILE_MAP_v0.2.tsv")
DIGEST_REL = Path("docs/spec/LOOM_TARGET_REQUIREMENT_DIGESTS_v0.3.2.tsv")
CHANGE_A_REL = Path("docs/audits/LOOM_REQUIREMENT_CHANGE_MANIFEST_v0.3_to_v0.3.1.tsv")
CHANGE_B_REL = Path("docs/audits/LOOM_REQUIREMENT_CHANGE_MANIFEST_v0.3.1_to_v0.3.2.tsv")
CONFORMANCE_REL = Path("docs/audits/LANGUAGE_COMPILER_CONFORMANCE_MATRIX.tsv")

REQ_RE = re.compile(r"(?m)^### (TARGET-[A-Z0-9-]+) — (.+)$")


def canonical_requirement_sections(text: str) -> list[dict[str, object]]:
    matches = list(REQ_RE.finditer(text))
    result: list[dict[str, object]] = []
    for idx, match in enumerate(matches):
        start = match.start()
        next_target = matches[idx + 1].start() if idx + 1 < len(matches) else len(text)
        level2 = re.search(r"(?m)^## ", text[match.end():next_target])
        end = match.end() + level2.start() if level2 else next_target
        raw = text[start:end].replace("\r\n", "\n").replace("\r", "\n")
        lines = [re.sub(r"[ \t]+$", "", line) for line in raw.split("\n")]
        canonical = "\n".join(lines).rstrip("\n") + "\n"
        encoded = canonical.encode("utf-8")
        result.append(
            {
                "requirement_id": match.group(1),
                "title": match.group(2).strip(),
                "sha256": hashlib.sha256(encoded).hexdigest(),
                "bytes": len(encoded),
            }
        )
    return result


def load_tsv(path: Path) -> list[dict[str, str]]:
    with path.open(encoding="utf-8", newline="") as handle:
        return list(csv.DictReader(handle, delimiter="\t"))


def fail(message: str, errors: list[str]) -> None:
    errors.append(message)


def has_archival_header(path: Path) -> bool:
    try:
        head = "\n".join(path.read_text(encoding="utf-8", errors="replace").splitlines()[:30]).upper()
    except OSError:
        return False
    return "SUPERSEDED" in head or "ARCHIVAL" in head or "HISTORICAL" in head


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo", type=Path, required=True)
    args = parser.parse_args()
    root = args.repo.resolve()
    errors: list[str] = []

    required = [
        TARGET_REL,
        ROADMAP_REL,
        PROFILE_REL,
        DIGEST_REL,
        CHANGE_A_REL,
        CHANGE_B_REL,
        CONFORMANCE_REL,
    ]
    for rel in required:
        if not (root / rel).is_file():
            fail(f"missing canonical file: {rel}", errors)

    if errors:
        for error in errors:
            print(f"ERROR: {error}", file=sys.stderr)
        return 1

    target_text = (root / TARGET_REL).read_text(encoding="utf-8")
    roadmap_text = (root / ROADMAP_REL).read_text(encoding="utf-8")

    if "**Version:** 0.3.2" not in target_text:
        fail("target version is not 0.3.2", errors)
    if "**Version:** 0.2.2" not in roadmap_text:
        fail("roadmap version is not 0.2.2", errors)

    requirements = canonical_requirement_sections(target_text)
    ids = [row["requirement_id"] for row in requirements]
    if len(ids) != 165:
        fail(f"expected 165 requirements, found {len(ids)}", errors)
    if len(set(ids)) != len(ids):
        fail("duplicate TARGET-* requirement IDs", errors)

    profile_rows = load_tsv(root / PROFILE_REL)
    digest_rows = load_tsv(root / DIGEST_REL)
    change_rows = load_tsv(root / CHANGE_B_REL)
    conformance_rows = load_tsv(root / CONFORMANCE_REL)

    profile_by_id = {row["requirement_id"]: row for row in profile_rows}
    digest_by_id = {row["requirement_id"]: row for row in digest_rows}
    change_by_id = {row["requirement_id"]: row for row in change_rows}
    conformance_by_id = {row["requirement_id"]: row for row in conformance_rows}

    if len(profile_by_id) != len(profile_rows):
        fail("duplicate profile-map requirement IDs", errors)
    if len(digest_by_id) != len(digest_rows):
        fail("duplicate digest-manifest requirement IDs", errors)
    if len(change_by_id) != len(change_rows):
        fail("duplicate v0.3.1-to-v0.3.2 change-manifest requirement IDs", errors)
    if len(conformance_by_id) != len(conformance_rows):
        fail("duplicate conformance-matrix requirement IDs", errors)
    if set(profile_by_id) != set(ids):
        fail("profile-map IDs do not exactly equal target requirement IDs", errors)
    if set(digest_by_id) != set(ids):
        fail("digest-manifest IDs do not exactly equal target requirement IDs", errors)
    if set(change_by_id) != set(ids):
        fail("change-manifest IDs do not exactly equal target requirement IDs", errors)
    if set(conformance_by_id) != set(ids):
        fail("conformance-matrix IDs do not exactly equal target requirement IDs", errors)

    for requirement in requirements:
        rid = str(requirement["requirement_id"])
        title = str(requirement["title"])
        profile = profile_by_id.get(rid)
        digest = digest_by_id.get(rid)
        change = change_by_id.get(rid)
        conformance = conformance_by_id.get(rid)
        if profile and profile.get("title") != title:
            fail(f"profile title mismatch for {rid}", errors)
        if digest:
            if digest.get("specification_version") != "0.3.2":
                fail(f"digest version mismatch for {rid}", errors)
            if digest.get("title") != title:
                fail(f"digest title mismatch for {rid}", errors)
            if digest.get("normative_text_sha256") != requirement["sha256"]:
                fail(f"digest mismatch for {rid}", errors)
            if digest.get("canonical_utf8_bytes") != str(requirement["bytes"]):
                fail(f"canonical byte-count mismatch for {rid}", errors)
        if change and conformance:
            expected_disposition = change.get("conformance_disposition")
            for field, expected in [
                ("specification_version", "0.3.2"),
                ("normative_text_sha256", str(requirement["sha256"])),
                ("title", title),
                ("primary_profile", profile.get("primary_profile") if profile else None),
                ("first_roadmap_gate", profile.get("first_roadmap_gate") if profile else None),
                ("change_kind", change.get("change_kind")),
                ("conformance_disposition", expected_disposition),
            ]:
                if conformance.get(field) != expected:
                    fail(f"conformance {field} mismatch for {rid}", errors)
            status = conformance.get("current_status", "")
            if not status:
                fail(f"conformance row has no current_status for {rid}", errors)
            if expected_disposition == "REVALIDATION_REQUIRED" and conformance.get("conformance_disposition") != "REVALIDATION_REQUIRED":
                fail(f"changed requirement is not marked REVALIDATION_REQUIRED: {rid}", errors)
            if status in {
                "CURRENT_IMPLEMENTED_CONFORMING",
                "CURRENT_IMPLEMENTED_SPEC_DRIFT",
                "PARTIAL_CURRENT_IMPLEMENTATION",
                "IMPLEMENTED_OUTSIDE_INTEGRATION",
            }:
                for field in ["evidence_commit", "source_evidence", "test_evidence"]:
                    if not conformance.get(field, "").strip():
                        fail(f"implemented conformance row lacks {field}: {rid}", errors)

    expected_refs = [
        str(TARGET_REL).replace("\\", "/"),
        str(PROFILE_REL).replace("\\", "/"),
        str(DIGEST_REL).replace("\\", "/"),
    ]
    for ref in expected_refs:
        if ref not in roadmap_text:
            fail(f"roadmap does not reference canonical artifact: {ref}", errors)

    # Current-authority drafts must not remain ambiguous in historical/root locations.
    ambiguous: list[Path] = []
    legacy_dir = root / "docs/specfications"
    if legacy_dir.exists():
        for path in legacy_dir.rglob("LOOM_LANGUAGE_COMPILER_TARGET*"):
            if path.is_file() and not has_archival_header(path):
                ambiguous.append(path)
    docs_root = root / "docs"
    if docs_root.exists():
        for path in docs_root.glob("LOOM_LANGUAGE_COMPILER_DEVELOPMENT_ROADMAP*"):
            if path.is_file() and path != root / ROADMAP_REL and not has_archival_header(path):
                ambiguous.append(path)
    if ambiguous:
        for path in ambiguous:
            fail(f"ambiguous non-archival prior authority file: {path.relative_to(root)}", errors)

    if errors:
        for error in errors:
            print(f"ERROR: {error}", file=sys.stderr)
        return 1

    print("VERIFIED_LOOM_AUTHORITY_PACKAGE_V0_3_2")
    print(f"requirements={len(requirements)}")
    print(f"target={TARGET_REL}")
    print(f"roadmap={ROADMAP_REL}")
    print(f"profile={PROFILE_REL}")
    print(f"digests={DIGEST_REL}")
    print(f"conformance={CONFORMANCE_REL}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
