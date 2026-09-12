from __future__ import annotations
import copy
import importlib.util
import tempfile
import unittest
from unittest import mock
from pathlib import Path

path = Path(__file__).parents[1] / "verify_loom_successor_package.py"
spec = importlib.util.spec_from_file_location("successor", path)
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)

class SuccessorPackageTests(unittest.TestCase):
    def test_fenced_fake_requirement_is_not_authority(self):
        fence = chr(96) * 3
        text = f"{fence}md\n### TARGET-FAKE-999 — fake\n{fence}\n### TARGET-TEST-001 — real\nbody\n"
        self.assertEqual(["TARGET-TEST-001"], list(m.sections(text)))

    def test_fenced_heading_does_not_end_requirement(self):
        text = "### TARGET-TEST-001 — real\n~~~md\n## appendix fake\n### TARGET-FAKE-999 — fake\n~~~\nbody\n"
        values = m.sections(text)
        self.assertEqual(1, len(values))
        self.assertIn("body", values["TARGET-TEST-001"]["canonical"])

    def test_level_four_retained_appendix_excluded(self):
        text = "### TARGET-TEST-001 — real\n#### detail\nbody\n## Appendix\noutside\n"
        canonical = m.sections(text)["TARGET-TEST-001"]["canonical"]
        self.assertIn("#### detail", canonical)
        self.assertNotIn("Appendix", canonical)

    def test_normalization_preserves_internal_blank_lines(self):
        text = "### TARGET-TEST-001 — real  \r\n\r\nbody  middle \t\r\n\r\n\r\nlast\r\n\r\n"
        expected = "### TARGET-TEST-001 — real\n\nbody  middle\n\n\nlast\n"
        row = m.sections(text)["TARGET-TEST-001"]
        self.assertEqual(expected, row["canonical"])
        self.assertEqual(m.sha(expected.encode()), row["sha256"])
        self.assertEqual(len(expected.encode()), row["bytes"])

    def test_duplicate_requirements_reject(self):
        with self.assertRaisesRegex(ValueError, "duplicate"):
            m.sections("### TARGET-TEST-001 — a\nx\n### TARGET-TEST-001 — b\ny\n")

    def test_unclosed_fence_rejects(self):
        with self.assertRaisesRegex(ValueError, "unclosed"):
            m.sections("### TARGET-TEST-001 — a\n~~~\n")

    def fixture(self):
        text = b"### TARGET-TEST-001 \xe2\x80\x94 real\nbody\n"
        profile = {"specification_version": m.VERSION, "requirement_id": "TARGET-TEST-001",
                   "title": "real", "primary_profile": "All", "applicability": "BASELINE",
                   "trigger": "every enabled profile", "first_roadmap_gate": "G1",
                   "evidence_gates": "G1", "status": "PROPOSED_NOT_ADOPTED"}
        gate = {"gate_id": "G1", "prerequisites": "none", "kind": "DOCUMENT", "exit_contract": "verify"}
        old = {"specification_version": "0.3.2", "requirement_id": "TARGET-TEST-001", "title": "real",
               "normative_text_sha256": "legacy-kept", "canonical_utf8_bytes": "1",
               "primary_profile": "All", "first_roadmap_gate": "G1"}
        prior = {"specification_version": "0.3.2", "requirement_id": "TARGET-TEST-001",
                 "normative_text_sha256": "old-hash", "title": "real", "primary_profile": "All",
                 "first_roadmap_gate": "G1", "change_kind": "UNCHANGED",
                 "conformance_disposition": "UNCHANGED_EVIDENCE_MAY_CARRY", "current_status": "HISTORICAL_IMPLEMENTED",
                 "evidence_commit": "old-revision", "source_evidence": "old-source", "test_evidence": "old-test", "notes": ""}
        return (text, text, m.tsv(list(profile), [profile]), m.tsv(list(gate), [gate]),
                m.tsv(list(old), [old]), m.tsv(list(prior), [prior]))

    def test_tables_deterministic_and_no_implicit_evidence_transfer(self):
        args = self.fixture()
        first = m.build_tables(*args)
        self.assertEqual(first, m.build_tables(*args))
        row = next(iter(m.read_tsv(first[m.MIGRATE], "requirement_id").values()))
        self.assertEqual("REVALIDATION_REQUIRED", row["migration_status"])
        self.assertEqual("HISTORICAL_IMPLEMENTED", row["prior_recorded_status"])

    def test_legacy_hash_preserved_separate_from_new_parser(self):
        result = m.build_tables(*self.fixture())
        row = next(iter(m.read_tsv(result[m.CHANGE], "requirement_id").values()))
        self.assertEqual("legacy-kept", row["legacy_manifest_sha256"])
        self.assertNotEqual("legacy-kept", row["old_text_compared_with_v2_sha256"])

    def test_source_change_without_id_change_updates_digest(self):
        args = list(self.fixture())
        old = m.build_tables(*args)
        args[0] = args[0].replace(b"body", b"changed")
        new = m.build_tables(*args)
        self.assertNotEqual(old[m.DIGEST], new[m.DIGEST])
        row = next(iter(m.read_tsv(new[m.CHANGE], "requirement_id").values()))
        self.assertEqual("REVISED_TEXT", row["text_disposition"])

    def test_missing_profile_and_wrong_gate_reject(self):
        args = self.fixture()
        reqs = m.sections(args[0].decode())
        profiles = m.read_tsv(args[2], "requirement_id")
        gates = m.read_tsv(args[3], "gate_id")
        with self.assertRaisesRegex(ValueError, "coverage"):
            m.validate_profiles(reqs, {}, gates)
        profiles["TARGET-TEST-001"]["evidence_gates"] = "missing"
        with self.assertRaisesRegex(ValueError, "undefined"):
            m.validate_profiles(reqs, profiles, gates)

    def test_cycle_and_duplicate_dependencies_reject(self):
        args = self.fixture()
        reqs = m.sections(args[0].decode())
        profiles = m.read_tsv(args[2], "requirement_id")
        for deps in ("G1", "G1;G1"):
            gates = m.read_tsv(args[3], "gate_id")
            gates["G1"]["prerequisites"] = deps
            with self.assertRaises(ValueError):
                m.validate_profiles(reqs, profiles, gates)

    def test_check_is_read_only_and_wrong_postimage_rejects(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            expected = {"tables/result.tsv": b"header\nresult\n"}
            m.verify_or_emit(expected, root, True)
            before = (root / "tables/result.tsv").read_bytes()
            m.verify_or_emit(expected, root, False)
            self.assertEqual(before, (root / "tables/result.tsv").read_bytes())
            (root / "tables/result.tsv").write_bytes(b"preimage")
            with self.assertRaisesRegex(ValueError, "postimage mismatch"):
                m.verify_or_emit(expected, root, False)
            self.assertEqual(b"preimage", (root / "tables/result.tsv").read_bytes())

    def test_missing_generated_file_rejects(self):
        with tempfile.TemporaryDirectory() as directory:
            with self.assertRaises(FileNotFoundError):
                m.verify_or_emit({"missing.tsv": b"expected"}, Path(directory), False)

    def test_restoration_rows_preserve_individual_schemes(self):
        old = "| " + " | ".join(["cata", "PURE_LOOM_LIBRARY", "gate", "Yes", "Optional", "schema", "PLANNED", "reason"]) + " |"
        new = old.replace("PLANNED", "PLANNED | UNVERIFIED_AT_SUCCESSOR")
        self.assertEqual(["cata"], m.restoration_rows(old))
        self.assertEqual(m.restoration_rows(old), m.restoration_rows(new))


    def test_strict_heading_subset_and_unicode_decimal_number(self):
        text = ("### TARGET-TEST-001 — real\n"
                " ### TARGET-FAKE-002 — indented\n"
                "###\tTARGET-FAKE-003 — tab\n"
                "#### retained\nbody\n"
                "### TARGET-TEST-\u0662 — unicode decimal\nlast\n")
        rows = m.sections(text)
        self.assertEqual(["TARGET-TEST-001", "TARGET-TEST-\u0662"], list(rows))
        self.assertIn("indented", rows["TARGET-TEST-001"]["canonical"])

    def test_fence_kind_length_and_indentation(self):
        ticks = chr(96)
        text = ("### TARGET-TEST-001 — real\n   " + ticks * 4 + "md\n"
                "~~~\n" + ticks * 3 + "\n"
                "### TARGET-FAKE-002 — inside\n"
                "  " + ticks * 5 + "\t\n"
                "### TARGET-TEST-002 — next\nbody\n")
        self.assertEqual(["TARGET-TEST-001", "TARGET-TEST-002"], list(m.sections(text)))

    def test_four_space_fence_and_backtick_info_are_not_openers(self):
        ticks = chr(96) * 3
        for opener in ("    " + ticks, ticks + "info" + chr(96)):
            text = opener + "\n### TARGET-TEST-001 — visible\nbody\n"
            self.assertEqual(["TARGET-TEST-001"], list(m.sections(text)))

    def test_new_package_selection_does_not_mutate_default(self):
        before = m.package_paths(m.VERSION)
        new = m.package_paths("0.4.0-draft.4")
        self.assertNotEqual(before["digest"], new["digest"])
        self.assertIn("v0.3-draft.2", new["profile"])
        self.assertEqual(before, m.package_paths(m.VERSION))
        with self.assertRaisesRegex(ValueError, "unsupported"):
            m.package_paths("latest")

    def test_cross_version_profile_rejects(self):
        args = self.fixture()
        with self.assertRaisesRegex(ValueError, "specification_version"):
            m.build_tables(*args, version="0.4.0-draft.4")

    def test_new_version_tables_have_no_old_version_output_alias(self):
        args = list(self.fixture())
        args[2] = args[2].replace(m.VERSION.encode(), b"0.4.0-draft.4")
        tables = m.build_tables(*args, version="0.4.0-draft.4")
        self.assertEqual(3, len(tables))
        self.assertTrue(all("draft.4.tsv" in p for p in tables))
        for data in tables.values():
            self.assertIn(b"0.4.0-draft.4", data)
        digests = m.read_tsv(tables[m.package_paths("0.4.0-draft.4")["digest"]], "requirement_id")
        self.assertEqual(m.PARSER, digests["TARGET-TEST-001"]["parser_schema"])

class DraftFiveChecks(unittest.TestCase):
    # Reuse fixture data without inheriting/rerunning the old tests.
    def draft5_fixture(self):
        args = list(SuccessorPackageTests.fixture(self))
        old_profile = args[2].replace(m.VERSION.encode(), b"0.4.0-draft.4")
        args[2] = args[2].replace(m.VERSION.encode(), b"0.4.0-draft.5")
        return args, old_profile

    def test_reserved_heading_lint_rejects_silent_malformed_variants(self):
        for heading in ("### TARGET-TEST-001 - wrong separator", "### TARGET-Test-001 — wrong domain",
                        "### TARGET-TEST-x — wrong number", "### TARGET-TEST-001 — "):
            with self.subTest(heading=heading), self.assertRaisesRegex(ValueError, "malformed reserved"):
                m.lint_reserved_headings(heading + "\nbody\n")

    def test_reserved_lint_preserves_v2_fences_and_unicode_digits(self):
        m.lint_reserved_headings("~~~md\n### TARGET-malformed\n~~~\n### TARGET-TEST-\u0662 — valid\n")
        self.assertIn("TARGET-TEST-\u0662", m.sections("### TARGET-TEST-\u0662 — valid\nbody\n"))

    def test_inventory_rejects_stale_summary_even_with_recomputed_outer_hash(self):
        args, prior = self.draft5_fixture()
        tables = m.build_tables(*args, version="0.4.0-draft.5", prior_profile_bytes=prior)
        summary = m.inventory_summary(tables, "0.4.0-draft.5")
        m.validate_current_inventory(summary, tables, "0.4.0-draft.5")
        stale = summary.replace("**1 retained text**", "**2 retained text**")
        self.assertNotEqual(m.sha(summary.encode()), m.sha(stale.encode()))
        with self.assertRaisesRegex(ValueError, "stale"):
            m.validate_current_inventory(stale, tables, "0.4.0-draft.5")

    def test_duplicate_manual_inventory_and_duplicate_summary_reject(self):
        args, prior = self.draft5_fixture()
        tables = m.build_tables(*args, version="0.4.0-draft.5", prior_profile_bytes=prior)
        summary = m.inventory_summary(tables, "0.4.0-draft.5")
        for text in (summary + "\n" + summary, summary + "\n| Requirement | Text versus v0.3.2 |"):
            with self.assertRaisesRegex(ValueError, "duplicate"):
                m.validate_current_inventory(text, tables, "0.4.0-draft.5")

    def test_prior_profile_required_and_version_checked(self):
        args, prior = self.draft5_fixture()
        for invalid in (None, prior.replace(b"0.4.0-draft.4", b"0.4.0-draft.3")):
            with self.assertRaisesRegex(ValueError, "prior profile|specification_version"):
                m.build_tables(*args, version="0.4.0-draft.5", prior_profile_bytes=invalid)

    def test_applicability_change_recorded_when_normative_text_is_identical(self):
        args, prior = self.draft5_fixture()
        args[2] = args[2].replace(b"BASELINE", b"CONDITIONAL")
        tables = m.build_tables(*args, version="0.4.0-draft.5", prior_profile_bytes=prior)
        row = next(iter(m.read_tsv(tables[m.package_paths("0.4.0-draft.5")["change"]], "requirement_id").values()))
        self.assertEqual("RETAINED_TEXT", row["text_disposition"])
        self.assertEqual("REVISED_ROUTING_OR_APPLICABILITY", row["profile_disposition"])
        self.assertEqual("applicability", row["changed_profile_fields"])
        self.assertEqual(m.sha(prior), row["previous_profile_sha256"])

    def binding(self, claim):
        return (claim, "workload-v1", "consumed-inputs-v1", "policy-threshold-v1", "owner-decision-v1")

    def evidence(self, claim, capabilities=frozenset()):
        return {k: self.binding(claim) for k in m.required_claim_evidence(claim, capabilities)}

    def test_foundation_scheduling_ancestors_without_conformance_reject(self):
        evidence = self.evidence("Foundation")
        evidence.pop("conformance")
        evidence["all-scheduling-ancestors"] = self.binding("Foundation")
        self.assertEqual({"conformance"}, m.missing_claim_evidence("Foundation", (), self.binding("Foundation"), evidence))

    def test_internal_capacity_cannot_satisfy_public_claim(self):
        evidence = self.evidence("PublicLanguage")
        evidence["capacity"] = ("InternalCapacity", *self.binding("PublicLanguage")[1:])
        self.assertEqual({"capacity"}, m.missing_claim_evidence("PublicLanguage", (), self.binding("PublicLanguage"), evidence))

    def test_public_language_requires_static_algebra(self):
        evidence = self.evidence("PublicLanguage")
        evidence.pop("local-static-algebra")
        self.assertEqual({"local-static-algebra"}, m.missing_claim_evidence("PublicLanguage", (), self.binding("PublicLanguage"), evidence))

    def test_unclaimed_dynamic_and_global_authority_not_required(self):
        evidence = self.evidence("PublicLanguage")
        self.assertNotIn("dynamic-complete-lifecycle", evidence)
        self.assertNotIn("global-imported-authority", evidence)
        # Necessary conditions only, not a complete conformance or approval decision.
        self.assertEqual(set(), m.missing_claim_evidence("PublicLanguage", (), self.binding("PublicLanguage"), evidence))

    def test_claimed_dynamic_requires_complete_lifecycle(self):
        evidence = self.evidence("PublicLanguage")
        self.assertEqual({"dynamic-complete-lifecycle"}, m.missing_claim_evidence(
            "PublicLanguage", {"DynamicModels"}, self.binding("PublicLanguage"), evidence))

    def test_imported_authority_is_conditionally_required(self):
        self.assertEqual({"global-imported-authority"}, m.missing_claim_evidence(
            "PublicLanguage", {"ImportedAuthority"}, self.binding("PublicLanguage"), self.evidence("PublicLanguage")))

    def test_generic_recursion_requires_fcon_concrete_does_not(self):
        evidence = self.evidence("GenericRecursionScheme")
        evidence.pop("W7-FCON")
        self.assertEqual({"W7-FCON"}, m.missing_claim_evidence(
            "GenericRecursionScheme", (), self.binding("GenericRecursionScheme"), evidence))
        self.assertNotIn("W7-FCON", m.required_claim_evidence("ConcreteRecursionScheme"))

    def test_claim_unknown_or_incomplete_binding_rejects(self):
        with self.assertRaises(ValueError):
            m.required_claim_evidence("unknown")
        with self.assertRaises(ValueError):
            m.required_claim_evidence("PublicLanguage", {"unregistered"})
        for binding in ((), ("Foundation", "", "input", "policy", "owner")):
            with self.assertRaises(ValueError):
                m.missing_claim_evidence("Foundation", (), binding, {})

    def routing(self):
        profiles = {}
        for key in ("TARGET-ALG-001", "TARGET-ALG-002", "TARGET-ALG-003", "TARGET-GEN-005", "TARGET-ALG-004"):
            profiles[key] = {"first_roadmap_gate": "W2-ALG", "primary_profile": "PublicLanguage",
                             "evidence_gates": "W2-PREVIEW;W4-DYN"}
        profiles["TARGET-REP-005"] = {"evidence_gates": "W4-DYN"}
        for key, gate in (("TARGET-MOD-005", "W0-A"), ("TARGET-PIPE-004", "W0-E"), ("TARGET-GEN-007", "W0-E")):
            profiles[key] = {"first_roadmap_gate": gate, "applicability": "BASELINE"}
        profiles["TARGET-RT-009"] = {"evidence_gates": "W1-FND"}
        gates = {g: {"prerequisites": "none"} for g in
                 ("W2-ID", "W1-INTEGRATION", "W2-ALG", "W2-GEN", "W2-AVS", "W2-PREVIEW", "W4-DYN", "W4-MG-BRIDGE", "W1-FND")}
        gates["W2-GEN"]["prerequisites"] = "W2-ALG"
        gates["W2-PREVIEW"]["prerequisites"] = "W2-GEN"
        gates["W4-DYN"]["prerequisites"] = "W2-ALG;W1-INTEGRATION"
        gates["W5-RAT"] = {"prerequisites": "W2-ALG;W2-AVS"}
        return profiles, gates, "Dynamic Model Capability; local static algebra", "not a complete acceptance algorithm", "W2-ALG; W4-DYN"

    def test_local_global_foundation_public_and_rational_routing(self):
        args = self.routing()
        m.validate_scope_routing(*args)
        for gate, deps in (("W2-ALG", "W4-MG-BRIDGE"), ("W4-DYN", "W4-MG-BRIDGE"),
                           ("W2-PREVIEW", "W4-DYN"), ("W1-FND", "W2-ALG"),
                           ("W5-RAT", "W2-AVS")):
            changed = copy.deepcopy(args)
            changed[1][gate]["prerequisites"] = deps
            with self.subTest(gate=gate), self.assertRaises(ValueError):
                m.validate_scope_routing(*changed)

    def test_late_first_consumers_and_hidden_baseline_reject(self):
        for key in ("TARGET-MOD-005", "TARGET-PIPE-004", "TARGET-GEN-007"):
            changed = copy.deepcopy(self.routing())
            changed[0][key]["first_roadmap_gate"] = "W2-PREVIEW"
            with self.assertRaisesRegex(ValueError, "late first-consumer"):
                m.validate_scope_routing(*changed)
        changed = copy.deepcopy(self.routing())
        changed[0]["TARGET-GEN-007"]["applicability"] = "CONDITIONAL"
        with self.assertRaisesRegex(ValueError, "baseline hidden"):
            m.validate_scope_routing(*changed)
        changed = copy.deepcopy(self.routing())
        changed[0]["TARGET-RT-009"]["evidence_gates"] = "W2-PREVIEW"
        with self.assertRaisesRegex(ValueError, "Foundation ABI"):
            m.validate_scope_routing(*changed)

class MaintenanceChecks(unittest.TestCase):
    def test_duplicate_headers_reject_before_overwriting_cells(self):
        with self.assertRaisesRegex(ValueError, "duplicate TSV header"):
            m.read_tsv(b"requirement_id\tapplicability\tapplicability\nA\tBASELINE\tCONDITIONAL\n", "requirement_id")

    def test_short_extra_and_blank_rows_reject(self):
        for row in (b"A\n", b"A\tB\tC\n", b"\n"):
            with self.subTest(row=row), self.assertRaisesRegex(ValueError, "width"):
                m.read_tsv(b"requirement_id\tvalue\n" + row, "requirement_id")

    def test_empty_duplicate_missing_headers_and_required_cells_reject(self):
        for raw in (b"", b"\tvalue\nA\tB\n", b"value\nA\n", b"requirement_id\tvalue\n \tB\n"):
            with self.subTest(raw=raw), self.assertRaises(ValueError):
                m.read_tsv(raw, "requirement_id")
        raw = SuccessorPackageTests.fixture(self)[2]
        rows = m.read_tsv(raw, "requirement_id")
        row = rows["TARGET-TEST-001"]
        for field in m.table_schema("profile", m.VERSION)["columns"]:
            changed = dict(row); changed.pop(field)
            with self.subTest(field=field), self.assertRaisesRegex(ValueError, "missing required TSV column"):
                m.read_table(m.tsv(list(changed), [changed]), "profile", m.VERSION)
            changed = dict(row); changed[field] = " "
            with self.assertRaisesRegex(ValueError, "missing required TSV cell"):
                m.read_table(m.tsv(list(changed), [changed]), "profile", m.VERSION)

    def test_versioned_enums_reject_without_inventing_text_enums(self):
        for version in m.PACKAGES:
            for kind in ("profile", "gates", "digest", "change", "migrate"):
                schema = m.table_schema(kind, version)
                row = {c: "text" for c in schema["columns"]}
                for c, allowed in schema["enums"].items():
                    row[c] = sorted(allowed)[0]
                for c in schema["optional"]:
                    row[c] = ""
                m.read_table(m.tsv(list(row), [row]), kind, version)
                for field in schema["enums"]:
                    changed = dict(row); changed[field] = "INVALID_ENUM_VALUE"
                    with self.subTest(kind=kind, version=version, field=field), self.assertRaisesRegex(ValueError, "invalid TSV enum"):
                        m.read_table(m.tsv(list(changed), [changed]), kind, version)
        # The installed historical schema deliberately treats these labels as text.
        prior = m.read_table(SuccessorPackageTests.fixture(self)[5], "prior", "0.3.2")
        self.assertEqual("HISTORICAL_IMPLEMENTED", prior["TARGET-TEST-001"]["current_status"])

    def test_extra_schema_columns_and_wrong_version_reject(self):
        raw = SuccessorPackageTests.fixture(self)[2]
        row = m.read_tsv(raw, "requirement_id")["TARGET-TEST-001"]
        row["unknown"] = "extra"
        with self.assertRaisesRegex(ValueError, "undeclared TSV"):
            m.read_table(m.tsv(list(row), [row]), "profile", m.VERSION)
        for args in (("profile", "latest"), ("legacy", m.VERSION), ("unknown", m.VERSION)):
            with self.assertRaises(ValueError):
                m.table_schema(*args)

    def test_explicit_optional_cells_and_csv_quoting_remain_valid(self):
        raw = SuccessorPackageTests.fixture(self)[5]
        row = m.read_tsv(raw, "requirement_id")["TARGET-TEST-001"]
        for column in m.table_schema("prior", "0.3.2")["optional"]:
            row[column] = ""
        row["notes"] = "historical\tcomment\nsecond line"
        parsed = m.read_table(m.tsv(list(row), [row]), "prior", "0.3.2")
        self.assertEqual(row, parsed["TARGET-TEST-001"])
        with self.assertRaisesRegex(ValueError, "malformed TSV"):
            m.read_tsv(b'requirement_id\tvalue\nA\t"unterminated\n', "requirement_id")

    def test_positive_local_ancestry_accepts_transitive_not_only_direct_edges(self):
        args = DraftFiveChecks.routing(self)
        args[1]["BRIDGE"] = {"prerequisites": "W2-ALG"}
        for gate in ("W2-GEN", "W2-PREVIEW", "W4-DYN"):
            args[1][gate]["prerequisites"] = "BRIDGE"
        m.validate_scope_routing(*args)

    def complete_fixture(self, root):
        version = "0.4.0-draft.5"
        paths = m.package_paths(version)
        profiles, gates, text, _, restore = DraftFiveChecks.routing(self)
        names = list(profiles) + [f"TARGET-FIXTURE-{i:03}" for i in range(185 - len(profiles))]
        target = f"**Version:** {version}\n{text}\n" + "".join(f"### {key} — fixture\nbody\n" for key in names)
        target += "## Current inventory\n"
        for key in names:
            overrides = profiles.get(key, {})
            profiles[key] = dict(specification_version=version, requirement_id=key, title="fixture",
                primary_profile="All", applicability="BASELINE", trigger="fixture",
                first_roadmap_gate="W1-FND", evidence_gates="W1-FND", status="PROPOSED_NOT_ADOPTED")
            profiles[key].update(overrides)
        for row in profiles.values():
            for gate in (row["first_roadmap_gate"], *row["evidence_gates"].split(";")):
                gates.setdefault(gate, {"prerequisites": "none"})
        for gate, row in gates.items():
            gates[gate] = dict(gate_id=gate, prerequisites=row["prerequisites"], kind="DOCUMENT", exit_contract="fixture")
        legacy = [dict(specification_version="0.3.2", requirement_id=key, title="fixture",
            normative_text_sha256="fixture", canonical_utf8_bytes="1", primary_profile="All", first_roadmap_gate="W1-FND") for key in names]
        prior = SuccessorPackageTests.fixture(self)[5]
        profile = m.tsv(list(next(iter(profiles.values()))), list(profiles.values()))
        gate_bytes = m.tsv(list(next(iter(gates.values()))), list(gates.values()))
        previous = profile.replace(version.encode(), b"0.4.0-draft.4")
        tables = m.build_tables(target.encode(), target.encode(), profile, gate_bytes, m.tsv(list(legacy[0]), legacy),
                               prior, version=version, prior_profile_bytes=previous)
        target += m.inventory_summary(tables, version) + "\n"
        rows = "\n".join(f"| leaf{i} | PURE_LOOM_LIBRARY | gate | Yes | Optional | schema | PLANNED | reason |" for i in range(103))
        fixture = {paths["spec"]: target.encode(), m.BASE: target.encode(), paths["profile"]: profile,
                   paths["gates"]: gate_bytes, m.LEGACY: m.tsv(list(legacy[0]), legacy), m.PRIOR: prior,
                   m.package_paths("0.4.0-draft.4")["profile"]: previous,
                   m.OLD_RESTORE: rows.encode(), paths["restore"]: (rows + "\n" + restore).encode()}
        for path, data in fixture.items():
            (root / path).parent.mkdir(parents=True, exist_ok=True); (root / path).write_bytes(data)
        self.sync_roadmap(root, paths, gates)
        return paths, gates, m.sha(target.encode())

    def sync_roadmap(self, root, paths, gates):
        (root / paths["roadmap"]).write_text("not a complete acceptance algorithm\n" +
            "\n".join("| " + " | ".join(row.values()) + " |" for row in gates.values()), encoding="utf-8")

    def test_full_verifier_rejects_synchronized_ancestry_mutations(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            paths, gates, digest = self.complete_fixture(root)
            entry = m.PACKAGES["0.4.0-draft.5"]
            with mock.patch.dict(m.PACKAGES, {"0.4.0-draft.5": (*entry[:2], digest)}):
                self.assertEqual("DOCUMENT_TABLES_VERIFIED", m.run(root, root, True, "0.4.0-draft.5")["state"])
                for gate, deps in (("W2-GEN", "W2-ID"), ("W2-PREVIEW", "W2-ID"), ("W4-DYN", "W1-INTEGRATION")):
                    changed = copy.deepcopy(gates); changed[gate]["prerequisites"] = deps
                    (root / paths["gates"]).write_bytes(m.tsv(list(next(iter(changed.values()))), list(changed.values())))
                    self.sync_roadmap(root, paths, changed)
                    with self.subTest(gate=gate), self.assertRaisesRegex(ValueError, "positive local algebra prerequisite"):
                        m.run(root, root, False, "0.4.0-draft.5")

if __name__ == "__main__":
    unittest.main()
