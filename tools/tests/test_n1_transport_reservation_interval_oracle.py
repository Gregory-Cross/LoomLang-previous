from __future__ import annotations

import copy
import importlib.util
from pathlib import Path
import sys
import unittest


ORACLE_PATH = Path(__file__).with_name("ei25_reservation_interval_oracle.py")
SPEC = importlib.util.spec_from_file_location("n1_reservation_oracle", ORACLE_PATH)
assert SPEC is not None and SPEC.loader is not None
oracle = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = oracle
SPEC.loader.exec_module(oracle)


def transport(**changes: object) -> dict[str, object]:
    result = dict.fromkeys((
        "graph_nodes", "occurrences", "child_edges", "roots", "stages",
        "parameters", "references", "application_calls", "bindings", "binding_uses",
        "definitions", "origins", "census_lets", "census_lambdas", "census_lambda_layers",
    ), 0)
    result["selected"] = False
    result["b12_kinds"] = [0, 0, 0]
    result.update(changes)
    return result


def independently_count_transport(rows: dict[str, object]) -> tuple[int, int]:
    if not rows["selected"]:
        return rows["roots"], 0
    # Enumerate logical populations: dense graph workspace, remaining checker
    # temporary populations, then the five retained maps. No oracle totals used.
    retained_maps = [
        rows["references"],
        rows["application_calls"] + rows["bindings"],
        rows["application_calls"],
        rows["bindings"],
        rows["binding_uses"],
    ]
    checker_temporaries = [
        rows["graph_nodes"], rows["graph_nodes"], rows["graph_nodes"],
        rows["graph_nodes"], rows["child_edges"], 1,
        rows["roots"], rows["stages"], rows["parameters"], rows["references"],
        rows["application_calls"], rows["bindings"], rows["bindings"],
        rows["binding_uses"], rows["binding_uses"],
        rows["origins"], rows["census_lets"], rows["census_lambdas"],
        rows["census_lambda_layers"], rows["definitions"], rows["definitions"],
        rows["definitions"],
    ]
    retained = sum(retained_maps)
    return sum(checker_temporaries) + retained, retained


def independently_count_b12(rows: dict[str, object]) -> int:
    # Enumerate the three retained owner arrays plus their total scalar, then
    # the maximum result/use seed populations. range exposes lengths without
    # allocating millions of records in numerical cap controls.
    owned = []
    if any(rows["b12_kinds"]):
        owned.extend([range(rows["definitions"]), range(rows["definitions"]),
                      range(rows["definitions"]), range(1)])
    if rows["selected"]:
        owned.extend([range(rows["application_calls"]), range(rows["binding_uses"])])
    return sum(len(population) for population in owned)


def input_record(mode: str = "fixture") -> dict[str, object]:
    return {
        "source": {
            "mode": mode, "source_records": 3, "imports": 0, "units": 0,
            "required_definitions": 0, "semantic_objects": 0,
            "protocol_entries": 0, "semantic_links": 0, "user_parameters": 0,
            "topology_constructions": 0, "topology_capture_paths": 0,
            "noncurrent_occurrence_paths": 0, "occurrence_weighted_capture_paths": 0,
        },
        "definitions": [],
        "a": {
            "traversal_invocations": 0, "traversal_catalogue_union": 0,
            "ordinary_invocations": 0, "ordinary_catalogue_union": 0,
        },
        "c_uses": [],
        "d": {
            "topology_owners": 0, "concrete_edges": 0, "open_dependencies": 0,
            "iterations": 0, "sccs": 0, "has_protocol_uses": False, "direct": [],
            "lookup": {"construction_relations": 0, "recursive_authorities": 0},
            "prospective_uses": 0,
            "index": {
                "direct_edges": 0, "candidate_edges": 0,
                "open_edges": 0, "cross_relations": 0,
            },
        },
        "terminal": dict.fromkeys((
            "native_direct_edges", "native_candidate_edges",
            "v4_call_paths_and_traversals", "v4_candidate_slots", "v4_iteration_paths",
            "v4_construction_paths", "v4_sccs", "v4_scc_members",
            "v4_max_ordinary_candidates",
        ), 0),
        "original_v4": None,
        "fresh_v4": dict.fromkeys((
            "protocol_requirements", "definition_identities", "protocol_identities",
            "constructions", "calls", "iterations", "traversals", "values", "sccs",
            "captures", "candidate_slots", "scc_members", "index_entries",
            "structural_path_elements",
        ), 0),
        "fixture_ordinals": 0,
    }


def inactive_definition(key: int, nodes: int) -> dict[str, object]:
    return {
        "key": key, "structural_occurrences": nodes, "fanouts": 0,
        "amplifying_fanouts": 0, "injections": 0, "callable_leaf_max": 1,
        "origin_catalogue": 0, "max_origin_list": 0, "profile_arity": 0,
        "noncurrent_constructions": 0, "current_closures": 0,
        "traversal_active": False, "ordinary_active": False,
    }


def empty_replay_expected(
    rows: dict[str, object], entry: bool, mode: str,
) -> dict[str, int]:
    """Independent overlap enumeration for the explicitly empty replay subject.

    All primitive resident/returned sizes below follow its zero scalar operands.
    Each list names the co-live owners at a lifetime boundary; no emitted peak,
    returned size or total is used as an input to this expected result.
    """
    checker, maps = independently_count_transport(rows)
    raw = max(checker, maps + (0 + 0 + 2 + 0 + 0))
    a_returned = 2
    a_native = 1 + 1 + max(raw, 12, a_returned)
    a_wrapped = max(a_native, a_returned + 5)
    a_native_validator = max(a_native, a_returned)
    a_wrapped_validator = max(a_wrapped, a_returned)
    entry_workspace = 4 + 12 if entry else 0
    source_returned = 1
    source_peak = 4 if mode == "fixture" else source_returned + max(20, 20)
    shadow_returned = 5 + int(entry)
    shadow_workspace = max(2, 10, 10, 10, 10, 10, entry_workspace)
    shadow_peak = 1 + shadow_returned + shadow_workspace
    shadow_validator = max(shadow_peak, shadow_returned + 1,
                           shadow_returned + entry_workspace)
    b_returned, b_peak = 1, max(4, entry_workspace)
    c_returned, c_peak = 1, 2
    f_parts = [(source_returned, source_peak), (shadow_returned, shadow_peak),
               (a_returned, a_wrapped), (a_returned, a_wrapped),
               (b_returned, b_peak), (c_returned, c_peak)]
    # Each F part coexists with exactly the earlier parts' returned authorities.
    f_peak = 1 + max(sum(r for r, _ in f_parts[:i]) + p
                     for i, (_, p) in enumerate(f_parts))
    f_returned = 1 + sum(r for r, _ in f_parts)
    fv_peak = max(shadow_validator, a_wrapped_validator,
                  a_wrapped_validator, b_peak, c_peak)
    predecessor_returned = 1 + shadow_returned + 2 * a_returned + b_returned + c_returned
    predecessor_peak = 1 + max(entry_workspace, a_native_validator,
                               a_native_validator, b_peak, c_peak, predecessor_returned)
    # Empty D owns one assembly record, one graph/core identity, two SCC records,
    # no blocker records, and the four baseline index records plus its header.
    assembly_returned, assembly_peak = 1, 2
    graph_peak, core_identity_peak = 1, 1
    scc_returned, scc_peak = 2, 4
    blocker_returned, blocker_peak = 0, 1
    index_returned = 1 + 4 + (3 if entry else 0)
    index_peak = index_returned + 1
    profile_records = 12 if entry else 7
    profile_eligible = profile_records + 1
    sort_workspace = 3 if entry else 0
    profile_peak = profile_eligible + sort_workspace
    spec_records = 10 if entry else 6
    pre_profile = profile_records + spec_records
    validator_residue = spec_records + 1
    copy_workspace = 1 + assembly_returned
    pre_overlaps = [
        predecessor_peak,
        predecessor_returned + index_peak,
        predecessor_returned + pre_profile + max(1, sort_workspace),
        predecessor_returned + pre_profile + copy_workspace,
        predecessor_returned + pre_profile + assembly_returned + assembly_peak,
        predecessor_returned + pre_profile + assembly_returned + graph_peak,
        predecessor_returned + pre_profile + assembly_returned + 1 + scc_peak,
        predecessor_returned + pre_profile + assembly_returned + 1
        + scc_returned + core_identity_peak,
        assembly_returned + spec_records + blocker_peak,
    ]
    validator_pre = 1 + max(pre_overlaps)
    core_returned = 1 + predecessor_returned + profile_records + assembly_returned + 1 + scc_returned
    native_returned = core_returned + blocker_returned + index_returned + 4
    native_overlaps = [
        profile_peak,
        profile_eligible + assembly_peak,
        profile_eligible + assembly_returned + graph_peak,
        profile_eligible + assembly_returned + 1 + scc_peak,
        profile_eligible + assembly_returned + 1 + scc_returned + predecessor_peak,
        profile_eligible + assembly_returned + 1 + scc_returned
        + predecessor_returned + core_identity_peak,
        profile_eligible + 2 * assembly_returned + 1 + scc_returned + predecessor_returned + 1,
        assembly_returned + core_returned + 1 + blocker_peak,
        assembly_returned + core_returned + 1 + blocker_returned + index_peak + 3,
        assembly_returned + native_returned,
    ]
    native_peak = 1 + max(native_overlaps)
    validator_returned = 2 + blocker_returned
    validator_post = assembly_returned + validator_residue + max(core_identity_peak, 2 + blocker_returned)
    validator_peak = max(validator_pre, assembly_returned + validator_residue + native_peak,
                         validator_post)
    # The two empty terminal projections each return one record and peak at three.
    terminal_peak = 1 + max(3, 1 + 3, 1 + 1 + 1)
    wrapper_returned = native_returned + blocker_returned + 4
    wrapper_peak = max(native_peak, native_returned + validator_peak,
                       native_returned + validator_returned + terminal_peak, wrapper_returned)
    independent_peak = max(validator_peak, validator_returned + terminal_peak,
                           validator_returned + 1 + spec_records + wrapper_peak)
    # Original V4 is absent; fresh empty V4 retains its two fixed records.
    resident_base = 3 + 0 + 2 + 16 + 0 + independently_count_b12(rows)
    top = {
        "top.U_F": f_peak,
        "top.f_plus_U_Fv": f_returned + fv_peak,
        f"top.f_plus_{spec_records}_plus_U_W": f_returned + spec_records + wrapper_peak,
        "top.f_plus_r_W": f_returned + wrapper_returned,
        "top.r_W_plus_U_I": wrapper_returned + independent_peak,
        "top.r_W": wrapper_returned,
    }
    expected = {
        "frozen.returned": f_returned, "frozen.peak": f_peak,
        "frozen.validator.peak": fv_peak,
        "d.predecessor.returned": predecessor_returned,
        "d.predecessor.peak": predecessor_peak,
        "d.v_pre": validator_pre, "d.native.returned": native_returned,
        "d.native.peak": native_peak, "d.validator.returned": validator_returned,
        "d.validator.peak": validator_peak,
        "wrapper.returned": wrapper_returned, "wrapper.peak": wrapper_peak,
        "independent.peak": independent_peak, "resident.base": resident_base,
        "top.max": max(top.values()), "interval": resident_base + max(top.values()),
        **top,
    }
    for a_mode in ("traversal", "ordinary"):
        for order in ("forward", "reverse"):
            prefix = f"a.{a_mode}.{order}"
            expected.update({f"{prefix}.W_raw": raw, f"{prefix}.W_final": 12,
                             f"{prefix}.native.returned": a_returned,
                             f"{prefix}.native.peak": a_native,
                             f"{prefix}.wrapped.returned": a_returned,
                             f"{prefix}.wrapped.peak": a_wrapped})
        expected[f"a.{a_mode}.native_validator.peak"] = a_native_validator
        expected[f"a.{a_mode}.wrapped_validator.peak"] = a_wrapped_validator
    return expected


class TransportReservationOracleTests(unittest.TestCase):
    def assert_components(self, actual: dict[str, int], expected: dict[str, int]) -> None:
        for name, value in expected.items():
            with self.subTest(component=name):
                self.assertEqual(actual[name], min(oracle.T, value))

    def test_absent_and_unselected_transport_preserve_legacy_json(self) -> None:
        for profile in (oracle.PROFILE_BASELINE, oracle.PROFILE_ENTRY):
            for mode in ("fixture", "production"):
                with self.subTest(profile=profile, source_mode=mode):
                    data = input_record(mode)
                    absent = oracle.evaluate_input(data, profile)
                    data["source"]["transport"] = transport(
                        graph_nodes=999, occurrences=888, child_edges=777,
                        references=66, application_calls=55, bindings=44, binding_uses=33)
                    self.assertEqual(oracle.evaluate_input(data, profile), absent)
                    schema = oracle.ENTRY_SCHEMA if profile == oracle.PROFILE_ENTRY else oracle.SCHEMA
                    record = {"schema": schema, "input": data,
                              "output": [{"name": n, "value": v} for n, v in absent.items()]}
                    if profile == oracle.PROFILE_ENTRY:
                        record["profile"] = profile
                    oracle.verify_record(record)

    def test_selected_no_output_rows_has_checker_bound_and_zero_retained_maps(self) -> None:
        rows = transport(selected=True, graph_nodes=20, occurrences=900,
                         child_edges=7, roots=2, stages=3, parameters=4)
        checker, maps = independently_count_transport(rows)
        self.assertGreater(checker, 0)
        self.assertEqual(maps, 0)
        self.assertEqual(oracle.transport_bounds({"transport": rows}), (checker, maps))
        for profile in (oracle.PROFILE_BASELINE, oracle.PROFILE_ENTRY):
            for mode in ("fixture", "production"):
                data = input_record(mode)
                data["source"]["transport"] = rows
                self.assert_components(oracle.evaluate_input(data, profile),
                                       empty_replay_expected(rows, profile == oracle.PROFILE_ENTRY, mode))

    def test_selected_retained_maps_coexist_with_inactive_raw_replay(self) -> None:
        rows = transport(selected=True, graph_nodes=4, occurrences=80, child_edges=3,
                         roots=1, stages=2, parameters=3, references=2,
                         application_calls=3, bindings=4, binding_uses=5)
        checker, maps = independently_count_transport(rows)
        self.assertGreater(maps, 0)
        self.assertEqual(oracle.transport_bounds({"transport": rows}), (checker, maps))
        nodes = [20, 10]
        # Four occurrence collections, owner rows, two common records, and the
        # largest inactive definition's five occurrence collections + 13 records.
        old_raw = sum(4 * n for n in nodes) + len(nodes) + 2 + max(5 * n + 13 for n in nodes)
        self.assertGreater(maps + old_raw, checker)
        for profile in (oracle.PROFILE_BASELINE, oracle.PROFILE_ENTRY):
            for mode in ("fixture", "production"):
                data = input_record(mode)
                data["source"]["transport"] = rows
                data["definitions"] = [inactive_definition(i, n) for i, n in enumerate(nodes)]
                actual = oracle.evaluate_input(data, profile)
                for a_mode in ("traversal", "ordinary"):
                    for order in ("forward", "reverse"):
                        prefix = f"a.{a_mode}.{order}"
                        self.assertEqual(actual[f"{prefix}.W_raw"], maps + old_raw)
                        self.assertEqual(actual[f"{prefix}.native.peak"],
                                         1 + 1 + max(maps + old_raw, sum(nodes) + 12, 2))
                        self.assertEqual(actual[f"{prefix}.native.returned"], 2)
                        self.assertEqual(actual[f"{prefix}.W_final"], sum(nodes) + 12)

    def test_retained_maps_overlap_active_history_and_entry_projection(self) -> None:
        rows = transport(selected=True, graph_nodes=4, occurrences=3, child_edges=2,
                         roots=1, references=2, application_calls=3, bindings=4, binding_uses=5)
        checker, maps = independently_count_transport(rows)
        data = input_record()
        definition = inactive_definition(0, 3)
        definition.update(traversal_active=True, ordinary_active=True,
                          origin_catalogue=2, max_origin_list=1)
        data["definitions"] = [definition]
        data["source"]["transport"] = rows
        data["source"]["projection_seed_nodes"] = 2
        # One generation across two origins produces ten history records per
        # structural occurrence; reconstruction owns four retained copies plus
        # two working copies, and the invocation path owns eleven records.
        history = 2 * 3 * ((2 * (2 + 1) // 2) + 1 * 2)
        reconstruction = 4 * history + 2 * history
        definition_workspace = 5 * 3 + history + 2 * reconstruction + 1 + 11 + 13
        common_workspace = 4 * 3 + 1 + 2
        final_workspace = 3 + 4 * history + 12
        for profile in (oracle.PROFILE_BASELINE, oracle.PROFILE_ENTRY):
            # Two projection state trees per occurrence and six temporaries;
            # nine-record tree width and four workspaces for each seed node.
            projection = (2 * 3 + 6) * (2 + 2 * 3 + 1) + 4 * 2 if profile == oracle.PROFILE_ENTRY else 0
            expected_raw = max(checker, maps + common_workspace + definition_workspace + projection)
            actual = oracle.evaluate_input(data, profile)
            for a_mode, returned in (("traversal", 2 + 2 * history),
                                     ("ordinary", 2 + 3 * history)):
                for order in ("forward", "reverse"):
                    prefix = f"a.{a_mode}.{order}"
                    self.assertEqual(actual[f"{prefix}.W_raw"], expected_raw)
                    self.assertEqual(actual[f"{prefix}.W_final"], final_workspace)
                    self.assertEqual(actual[f"{prefix}.native.returned"], returned)
                    native_peak = 1 + (2 * history + 1) + max(expected_raw, final_workspace, returned)
                    self.assertEqual(actual[f"{prefix}.native.peak"], native_peak)
                    self.assertEqual(actual[f"{prefix}.wrapped.peak"],
                                     max(native_peak, returned + max(2 * history, history + 5)))

    def test_dense_nodes_and_child_edges_are_distinct_from_occurrences(self) -> None:
        rows = transport(selected=True, graph_nodes=100, occurrences=1, child_edges=7, roots=1)
        data = input_record()
        data["source"]["transport"] = rows
        original = oracle.evaluate_input(data)
        data["source"]["transport"] = {**rows, "occurrences": 10000}
        self.assertEqual(oracle.evaluate_input(data), original)
        for field, increment in (("graph_nodes", 11), ("child_edges", 13)):
            changed_rows = {**rows, field: rows[field] + increment}
            data["source"]["transport"] = changed_rows
            changed = oracle.evaluate_input(data)
            checker, _ = independently_count_transport(changed_rows)
            for a_mode in ("traversal", "ordinary"):
                for order in ("forward", "reverse"):
                    key = f"a.{a_mode}.{order}.W_raw"
                    self.assertEqual(changed[key], checker)
                    self.assertGreater(changed[key], original[key])

    def test_empty_and_selected_transport_propagate_through_full_interval(self) -> None:
        subjects = [transport(), transport(
            selected=True, graph_nodes=1000, occurrences=4000, child_edges=6,
            roots=1, stages=2, parameters=3, references=3,
            application_calls=2, bindings=4, binding_uses=5)]
        for rows in subjects:
            for profile in (oracle.PROFILE_BASELINE, oracle.PROFILE_ENTRY):
                for mode in ("fixture", "production"):
                    with self.subTest(selected=rows["selected"], profile=profile, source_mode=mode):
                        data = input_record(mode)
                        data["source"]["transport"] = rows
                        expected = empty_replay_expected(rows, profile == oracle.PROFILE_ENTRY, mode)
                        actual = oracle.evaluate_input(data, profile)
                        self.assert_components(actual, expected)
                        plain = copy.deepcopy(data)
                        del plain["source"]["transport"]
                        plain_result = oracle.evaluate_input(plain, profile)
                        for name in actual:
                            if name.endswith(".returned") or name in ("resident.original", "resident.fresh"):
                                self.assertEqual(actual[name], plain_result[name])
                        self.assertEqual(actual["resident.base"] - plain_result["resident.base"],
                                         independently_count_b12(rows))

    def test_exact_ceiling_and_one_over_are_numerical_interval_subjects(self) -> None:
        # With dominant checker storage, the explicitly enumerated overlap adds
        # 124 baseline records / 155 entry records to H for this zero-replay input.
        # These are scalar algebra subjects; they claim no real source admission.
        for profile, overlap in ((oracle.PROFILE_BASELINE, 124), (oracle.PROFILE_ENTRY, 155)):
            for wanted in (oracle.C, oracle.C + 1):
                with self.subTest(profile=profile, interval=wanted):
                    checker = wanted - overlap
                    rows = transport(selected=True, child_edges=checker - 1, roots=0)
                    data = input_record()
                    data["source"]["transport"] = rows
                    expected = empty_replay_expected(rows, profile == oracle.PROFILE_ENTRY, "fixture")
                    self.assertEqual(expected["interval"], wanted)
                    self.assert_components(oracle.evaluate_input(data, profile), expected)


if __name__ == "__main__":
    unittest.main()
