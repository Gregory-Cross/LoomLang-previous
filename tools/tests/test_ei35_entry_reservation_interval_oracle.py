from __future__ import annotations

import copy
import importlib.util
from pathlib import Path
import sys
import unittest


ORACLE_PATH = Path(__file__).with_name("ei25_reservation_interval_oracle.py")
SPEC = importlib.util.spec_from_file_location("reservation_oracle", ORACLE_PATH)
assert SPEC is not None and SPEC.loader is not None
oracle = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = oracle
SPEC.loader.exec_module(oracle)


def v4() -> dict[str, int]:
    return {
        "protocol_requirements": 0,
        "definition_identities": 0,
        "protocol_identities": 0,
        "constructions": 0,
        "calls": 0,
        "iterations": 0,
        "traversals": 0,
        "values": 0,
        "sccs": 0,
        "captures": 0,
        "candidate_slots": 0,
        "scc_members": 0,
        "index_entries": 0,
        "structural_path_elements": 0,
    }


def input_record() -> dict[str, object]:
    return {
        "source": {
            "mode": "fixture",
            "source_records": 0,
            "imports": 0,
            "units": 0,
            "required_definitions": 0,
            "semantic_objects": 2,
            "protocol_entries": 0,
            "semantic_links": 1,
            "user_parameters": 0,
            "topology_constructions": 0,
            "topology_capture_paths": 0,
            "noncurrent_occurrence_paths": 0,
            "occurrence_weighted_capture_paths": 0,
        },
        "definitions": [{
            "key": 0,
            "structural_occurrences": 0,
            "fanouts": 0,
            "amplifying_fanouts": 0,
            "injections": 0,
            "callable_leaf_max": 1,
            "origin_catalogue": 0,
            "max_origin_list": 0,
            "profile_arity": 0,
            "noncurrent_constructions": 0,
            "current_closures": 0,
            "traversal_active": False,
            "ordinary_active": False,
        }],
        "a": {
            "traversal_invocations": 0,
            "traversal_catalogue_union": 0,
            "ordinary_invocations": 0,
            "ordinary_catalogue_union": 0,
        },
        "c_uses": [],
        "d": {
            "topology_owners": 1,
            "concrete_edges": 0,
            "open_dependencies": 0,
            "iterations": 0,
            "sccs": 0,
            "has_protocol_uses": False,
            "direct": [{
                "profile_arity": 0,
                "arguments": 0,
                "inherited_current": 0,
                "max_product_width": 0,
            }],
            "lookup": {"construction_relations": 0, "recursive_authorities": 0},
            "prospective_uses": 0,
            "index": {
                "direct_edges": 0,
                "candidate_edges": 0,
                "open_edges": 0,
                "cross_relations": 0,
            },
        },
        "terminal": {
            "native_direct_edges": 0,
            "native_candidate_edges": 0,
            "v4_call_paths_and_traversals": 0,
            "v4_candidate_slots": 0,
            "v4_iteration_paths": 0,
            "v4_construction_paths": 0,
            "v4_sccs": 0,
            "v4_scc_members": 0,
            "v4_max_ordinary_candidates": 0,
        },
        "original_v4": None,
        "fresh_v4": v4(),
        "fixture_ordinals": 0,
    }


class EntryOracleTests(unittest.TestCase):
    def test_projection_scaffold_is_charged_without_known_origins(self) -> None:
        data = input_record()
        data["definitions"][0].update(structural_occurrences=3, fanouts=2,
                                      injections=1, ordinary_active=True)
        original = oracle.evaluate_input(data, oracle.PROFILE_ENTRY)
        baseline = oracle.evaluate_input(data)
        data["source"]["projection_seed_nodes"] = 3
        projected = oracle.evaluate_input(data, oracle.PROFILE_ENTRY)
        # Two state trees/occurrence, six temporaries, four seed workspaces.
        expected = (2 * 3 + 6) * (3 + 2 * 3 + 1) * (1 + 1) * 2**2 + 4 * 3
        for order in ("forward", "reverse"):
            key = f"a.ordinary.{order}.W_raw"
            self.assertEqual(projected[key] - original[key], expected)
        self.assertEqual(oracle.evaluate_input(data), baseline)

    def test_entry_component_deltas_are_explicit(self) -> None:
        data = input_record()
        baseline = oracle.evaluate_input(data)
        entry = oracle.evaluate_input(data, oracle.PROFILE_ENTRY)
        self.assertEqual(entry["shadow.sigma"], baseline["shadow.sigma"] + 1)
        self.assertEqual(entry["shadow.workspace"], 40)
        self.assertEqual(entry["b.returned"], baseline["b.returned"] + 1)
        self.assertEqual(entry["b.peak"], 40)
        self.assertEqual(entry["d.L"], baseline["d.L"] + 2)
        self.assertEqual(entry["d.direct[0].U_direct"], 40)
        self.assertEqual(entry["d.d"], 40)
        self.assertEqual(entry["d.J"], baseline["d.J"] + 5)
        self.assertEqual(entry["d.profile.returned"], 13)
        self.assertEqual(entry["d.profile.peak"], 16)
        self.assertNotIn("top.f_plus_6_plus_U_W", entry)
        self.assertIn("top.f_plus_10_plus_U_W", entry)

    def test_entry_schema_requires_explicit_profile(self) -> None:
        data = input_record()
        result = oracle.evaluate_input(data, oracle.PROFILE_ENTRY)
        record = {
            "schema": oracle.ENTRY_SCHEMA,
            "profile": oracle.PROFILE_ENTRY,
            "input": data,
            "output": [
                {"name": name, "value": value} for name, value in result.items()
            ],
        }
        oracle.verify_record(record)
        missing = copy.deepcopy(record)
        del missing["profile"]
        with self.assertRaisesRegex(AssertionError, "explicit profile"):
            oracle.verify_record(missing)

    def test_baseline_output_surface_is_unchanged(self) -> None:
        data = input_record()
        del data["definitions"][0]["amplifying_fanouts"]
        result = oracle.evaluate_input(data)
        record = {
            "schema": oracle.SCHEMA,
            "input": data,
            "output": [
                {"name": name, "value": value} for name, value in result.items()
            ],
        }
        oracle.verify_record(record)
        self.assertIn("top.f_plus_6_plus_U_W", result)
        self.assertNotIn("top.f_plus_10_plus_U_W", result)


if __name__ == "__main__":
    unittest.main()
