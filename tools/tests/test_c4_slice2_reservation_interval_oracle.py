"""Independent scalar controls for C4 alpha. These are not source admission."""
from __future__ import annotations
import copy
import importlib.util
import itertools
from pathlib import Path
import sys
import unittest

spec = importlib.util.spec_from_file_location(
    "c4_entry_inputs", Path(__file__).with_name("test_ei35_entry_reservation_interval_oracle.py"))
if spec is None or spec.loader is None:
    raise RuntimeError("entry operand helper unavailable")
entry = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = entry
spec.loader.exec_module(entry)
oracle = entry.oracle

def data():
    result = entry.input_record()
    prototype = result["definitions"][0]
    result["definitions"] = [copy.deepcopy(prototype) for _ in range(3)]
    for i, definition in enumerate(result["definitions"]):
        definition["key"] = i
    result["definitions"][1].update(profile_arity=1, noncurrent_constructions=1)
    result["definitions"][2].update(profile_arity=2, noncurrent_constructions=2)
    result["c_uses"] = [potential(0, [1, 2]), potential(0, [1, 2])]
    return result

def potential(owner, keys):
    return {"kind": "potential", "owner": owner,
            "arms": [{"definition_key": k} for k in keys]}

def closed(keys):
    return {"kind": "closed", "arms": [{"definition_key": k} for k in keys]}

class C4AlphaTests(unittest.TestCase):
    def test_literal_two_use_price_and_actual_open_closed(self):
        current = data()
        actual = copy.deepcopy(current)
        actual["c_uses"] = [closed([1]), {"kind": "open"}]
        for profile in (oracle.PROFILE_BASELINE, oracle.PROFILE_ENTRY):
            alpha = oracle.evaluate_input(current, profile)
            bounded = oracle.evaluate_input(actual, profile)
            self.assertEqual((alpha["c.returned"], alpha["c.peak"]), (255, 269))
            self.assertEqual((bounded["c.returned"], bounded["c.peak"]), (64, 73))

    def test_all_nonempty_subset_and_open_combinations_are_bounded(self):
        current = data()
        # Enumerate actual results; do not obtain maxima from the alpha output.
        outcomes = [{"kind": "open"}, closed([1]), closed([2]), closed([1, 2])]
        observed = []
        for left, right in itertools.product(outcomes, repeat=2):
            actual = copy.deepcopy(current)
            actual["c_uses"] = [left, right]
            result = oracle.evaluate_input(actual)
            observed.append((result["c.returned"], result["c.peak"]))
            self.assertLessEqual(result["c.returned"], 255)
            self.assertLessEqual(result["c.peak"], 269)
        self.assertEqual(max(observed), (255, 269))

    def test_empty_helper_set_is_conservative_private_price(self):
        current = data()
        current["c_uses"] = [potential(0, [])]
        result = oracle.evaluate_input(current)
        self.assertEqual((result["c.returned"], result["c.peak"]), (10, 12))
        current["c_uses"] = []
        result = oracle.evaluate_input(current)
        self.assertEqual((result["c.returned"], result["c.peak"]), (1, 2))

    def test_owner_and_helper_resolution_fail(self):
        for invalid, reason in [(potential(99, [1]), "missing definition key 99"),
                                (potential(0, [99]), "missing definition key 99")]:
            current = data()
            current["c_uses"] = [invalid]
            with self.assertRaisesRegex(ValueError, reason):
                oracle.evaluate_input(current)

    def test_order_duplicate_and_changed_owner_population_fail(self):
        for keys in ([2, 1], [1, 1]):
            current = data()
            current["c_uses"] = [potential(0, keys)]
            with self.assertRaisesRegex(ValueError, "non-increasing helper keys"):
                oracle.evaluate_input(current)
        current = data()
        current["c_uses"] = [potential(0, [1]), potential(0, [2])]
        with self.assertRaisesRegex(ValueError, "owner helper population changed"):
            oracle.evaluate_input(current)

    def test_distinct_owner_populations_are_not_conflated(self):
        current = data()
        current["c_uses"] = [potential(0, [1]), potential(2, [2]), potential(0, [1])]
        result = oracle.evaluate_input(current)
        # z=2 =>59, z=3 =>77, repeated first59, plus program header1.
        self.assertEqual(result["c.returned"], 1 + 59 + 77 + 59)

    def test_reported_total_mutation_is_detected_and_new_marker_parses(self):
        import json
        current = data()
        output = oracle.evaluate_input(current)
        record = {"schema": oracle.REFINED_SCHEMA, "input": current,
                  "output": [{"name": k, "value": v} for k, v in output.items()]}
        parsed = list(oracle.records(["C4_SLICE2_ORACLE " + json.dumps(record)]))
        self.assertEqual(len(parsed), 1)
        oracle.verify_record(parsed[0])
        record["output"][-1]["value"] += 1
        with self.assertRaises(AssertionError):
            oracle.verify_record(record)

    def test_c4_weight_arrays_are_versioned_and_independently_counted(self):
        rows = {name: 0 for name in ("origins", "census_lets", "census_lambdas",
                "census_lambda_layers", "roots", "application_calls", "binding_uses")}
        rows.update(selected=False, definitions=3, b12_kinds=[0, 1, 2])
        source = {"transport": rows}
        prior = sum(len(x) for x in [range(3), range(3), range(3), range(1)])
        expected = prior + sum(len(x) for x in [range(3), range(3)])
        self.assertEqual(oracle.b12_retained_bound(source), prior)
        rows["c4_checked_weights"] = True
        self.assertEqual(oracle.b12_retained_bound(source), expected)
        current = data()
        current["source"]["transport"] = rows
        output = oracle.evaluate_input(current)
        rows["b12_retained_allowance"] = expected
        record = {"schema": oracle.REFINED_SCHEMA, "input": current,
                  "output": [{"name": k, "value": v} for k, v in output.items()]}
        oracle.verify_record(record)
        rows["b12_retained_allowance"] = prior
        self.assertEqual(oracle.evaluate_input(current), output)
        with self.assertRaisesRegex(AssertionError, "reported b12_retained_allowance"):
            oracle.verify_record(record)
        rows["b12_kinds"] = [0, 0, 0]
        self.assertEqual(oracle.b12_retained_bound(source), 0)

    def test_c4_marker_cannot_silently_fall_back_to_history(self):
        rows = {name: 0 for name in ("definitions", "origins", "census_lets",
                "census_lambdas", "census_lambda_layers", "roots",
                "application_calls", "binding_uses")}
        rows.update(selected=False, b12_kinds=[0, 0, 0])
        for invalid in (1, "true", None):
            rows["c4_checked_weights"] = invalid
            with self.assertRaisesRegex(ValueError, "marker must be boolean"):
                oracle.b12_retained_bound({"transport": rows})
        rows["c4_checked_weights"] = True
        del rows["b12_kinds"]
        with self.assertRaisesRegex(ValueError, "requires b12_kinds marker"):
            oracle.b12_retained_bound({"transport": rows})

if __name__ == "__main__":
    unittest.main()
