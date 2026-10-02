from __future__ import annotations

import copy
import importlib.util
from pathlib import Path
import sys
import unittest


N1_PATH = Path(__file__).with_name("test_n1_transport_reservation_interval_oracle.py")
SPEC = importlib.util.spec_from_file_location("c3_n1_controls", N1_PATH)
if SPEC is None or SPEC.loader is None:
    raise RuntimeError("cannot load independent N1 populations")
n1 = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = n1
SPEC.loader.exec_module(n1)
oracle = n1.oracle


class C3ReservationOracleTests(unittest.TestCase):
    def test_empty_raw_and_scalar_source_roots_keep_zero_census_allowance(self) -> None:
        for roots in (0, 1):
            with self.subTest(roots=roots):
                rows = n1.transport(definitions=2, roots=roots)
                self.assertEqual(n1.independently_count_b12(rows), 0)
                self.assertEqual(oracle.b12_retained_bound({"transport": rows}), 0)
                # The scalar textual prefix survives despite no B12 arrays.
                self.assertEqual(oracle.transport_bounds({"transport": rows}), (roots, 0))

    def test_unreachable_arena_kind_retains_all_owner_arrays_in_both_profiles(self) -> None:
        for kinds in ([1, 0, 0], [0, 1, 0], [0, 0, 1]):
            rows = n1.transport(definitions=3, b12_kinds=kinds)
            # No reachable A use or construction is supplied. Arena presence,
            # rather than active rows or selected transport, owns the arrays.
            data = n1.input_record()
            data["definitions"] = [n1.inactive_definition(i, 0) for i in range(3)]
            data["source"]["transport"] = rows
            populations = [range(3), range(3), range(3), range(1)]
            expected = sum(len(population) for population in populations)
            self.assertEqual(oracle.b12_retained_bound(data["source"]), expected)
            for profile in (oracle.PROFILE_BASELINE, oracle.PROFILE_ENTRY):
                plain = copy.deepcopy(data)
                plain["source"]["transport"]["b12_kinds"] = [0, 0, 0]
                actual = oracle.evaluate_input(data, profile)
                previous = oracle.evaluate_input(plain, profile)
                self.assertEqual(actual["resident.base"] - previous["resident.base"], expected)
                self.assertEqual(actual["interval"] - previous["interval"], expected)
                for name in actual:
                    if name not in ("resident.base", "interval"):
                        self.assertEqual(actual[name], previous[name])

    def test_selected_seed_upper_allowance_is_separate_from_returned_checker_maps(self) -> None:
        rows = n1.transport(selected=True, definitions=2, b12_kinds=[0, 0, 1],
                            application_calls=3, binding_uses=5, bindings=4, references=2)
        data = n1.input_record()
        data["source"]["transport"] = rows
        retained_owners = [range(2), range(2), range(2), range(1), range(3), range(5)]
        expected = sum(len(population) for population in retained_owners)
        self.assertEqual(oracle.b12_retained_bound(data["source"]), expected)
        checker, maps = n1.independently_count_transport(rows)
        self.assertEqual(oracle.transport_bounds(data["source"]), (checker, maps))
        self.assertNotEqual(maps, expected)
        for profile in (oracle.PROFILE_BASELINE, oracle.PROFILE_ENTRY):
            expected_replay = n1.empty_replay_expected(rows, profile == oracle.PROFILE_ENTRY, "fixture")
            actual = oracle.evaluate_input(data, profile)
            self.assertEqual(actual["resident.base"], expected_replay["resident.base"])
            self.assertEqual(actual["interval"], expected_replay["interval"])
        unselected = {**rows, "selected": False}
        self.assertEqual(oracle.b12_retained_bound({"transport": unselected}),
                         sum(len(population) for population in retained_owners[:4]))

    def test_modern_checker_counts_c2_populations_and_historical_route_stays_explicit(self) -> None:
        rows = n1.transport(selected=True, definitions=2, origins=3, census_lets=4,
                            census_lambdas=5, census_lambda_layers=6, graph_nodes=7,
                            child_edges=8, roots=9, stages=10, parameters=11,
                            references=12, application_calls=13, bindings=14, binding_uses=15)
        checker, maps = n1.independently_count_transport(rows)
        self.assertEqual(oracle.transport_bounds({"transport": rows}), (checker, maps))
        historical = dict(rows)
        del historical["b12_kinds"]
        old_populations = [7, 7, 7, 7, 7, 8, 1, 9, 10, 11, 12, 12,
                           13, 13, 13, 14, 14, 14, 14, 15, 15, 15]
        self.assertEqual(oracle.transport_bounds({"transport": historical}),
                         (sum(old_populations), maps))
        self.assertNotEqual(checker, sum(old_populations))
        self.assertEqual(oracle.b12_retained_bound({"transport": historical}), 0)
        # Absence is a replay-version distinction, never a missing-field default
        # for a record that does carry the current primitive marker.
        incomplete = dict(rows)
        del incomplete["definitions"]
        with self.assertRaisesRegex(ValueError, "primitive transport extent missing"):
            oracle.evaluate_input({**n1.input_record(), "source": {
                **n1.input_record()["source"], "transport": incomplete}})

    def test_reported_allowance_is_not_an_oracle_input_and_forgery_is_detected(self) -> None:
        data = n1.input_record()
        data["source"]["transport"] = n1.transport(definitions=2, b12_kinds=[0, 0, 1])
        original = oracle.evaluate_input(data)
        # A false reported total must never alter independently computed peaks.
        data["source"]["transport"]["b12_retained_allowance"] = oracle.T
        self.assertEqual(oracle.evaluate_input(data), original)
        record = {"schema": oracle.REFINED_SCHEMA, "input": data,
                  "output": [{"name": name, "value": value} for name, value in original.items()]}
        with self.assertRaisesRegex(AssertionError, "reported b12_retained_allowance"):
            oracle.verify_record(record)
        data["source"]["transport"]["b12_retained_allowance"] = n1.independently_count_b12(
            data["source"]["transport"])
        oracle.verify_record(record)

    def test_incomplete_or_invalid_current_operands_do_not_fall_back_to_history(self) -> None:
        for kinds in ([], [0, 0], [0, 0, 0, 0], [False, 0, 0], [-1, 0, 0], [2**64, 0, 0]):
            with self.subTest(kinds=kinds):
                rows = n1.transport(b12_kinds=kinds)
                with self.assertRaisesRegex(ValueError, "exactly three u64"):
                    oracle.b12_retained_bound({"transport": rows})
        rows = n1.transport()
        del rows["b12_kinds"]
        rows["b12_retained_allowance"] = 0
        with self.assertRaisesRegex(ValueError, "requires b12_kinds marker"):
            oracle.b12_retained_bound({"transport": rows})

    def test_exact_ceiling_and_crossover_include_the_total_scalar(self) -> None:
        # Numerical interval subjects, not native source-admission evidence.
        # An unreachable kind with zero owners still retains its total scalar.
        for profile in (oracle.PROFILE_BASELINE, oracle.PROFILE_ENTRY):
            rows = n1.transport()
            base = n1.empty_replay_expected(rows, profile == oracle.PROFILE_ENTRY, "fixture")
            data = n1.input_record()
            data["source"]["transport"] = rows
            data["source"]["source_records"] += oracle.C - 1 - base["interval"]
            before = oracle.evaluate_input(data, profile)
            self.assertEqual(before["interval"], oracle.C - 1)
            rows["b12_kinds"] = [0, 0, 1]
            self.assertEqual(n1.independently_count_b12(rows), len(range(1)))
            exact = oracle.evaluate_input(data, profile)
            self.assertEqual(exact["interval"], oracle.C)
            data["source"]["source_records"] += 1
            over = oracle.evaluate_input(data, profile)
            self.assertEqual(over["interval"], oracle.T)
            data["source"]["source_records"] += 100
            self.assertEqual(oracle.evaluate_input(data, profile)["interval"], oracle.T)


if __name__ == "__main__":
    unittest.main()
