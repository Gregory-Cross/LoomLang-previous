"""Independent scalar controls for the C4 Slice 3 interval terms.

NOT RUN at proposal delivery. Expected values follow the reviewed storage
account (C4 Slice 3 R0 SCANNER_ACCOUNT and R1 ACCOUNT_R1 storage rows):
- the scanner window, scan_max_depth + 2 logical records, is live in the I1
  shadow stage, in every A raw workspace and in B;
- one post-A uniqueness index, stage(0, max(T_u, O_u) + 2), sits between A
  ordinary and B in the frozen composition;
- one ScanTotals record stays resident until reverse F returns.
Records without scan_max_depth are historical and keep the old equations.
Expectations are composed here from reported operands; no expected value is
read back from the emitted total it checks.
"""
from __future__ import annotations

import importlib.util
from pathlib import Path
import sys
import unittest

spec = importlib.util.spec_from_file_location(
    "c4_slice3_entry_inputs",
    Path(__file__).with_name("test_ei35_entry_reservation_interval_oracle.py"),
)
if spec is None or spec.loader is None:
    raise RuntimeError("entry operand helper unavailable")
entry = importlib.util.module_from_spec(spec)
sys.modules[spec.name] = entry
spec.loader.exec_module(entry)
oracle = entry.oracle

A_PREFIXES = [
    f"a.{mode}.{order}"
    for mode in ("traversal", "ordinary")
    for order in ("forward", "reverse")
]


def record(depth=None, traversal=0, ordinary=0):
    result = entry.input_record()
    result["a"]["traversal_invocations"] = traversal
    result["a"]["ordinary_invocations"] = ordinary
    if depth is not None:
        result["source"]["scan_max_depth"] = depth
    return result


def compose(stages):
    """The frozen composition rule: each stage peaks over the returned prefix."""
    prefix = 0
    inner = 0
    for returned, peak in stages:
        inner = max(inner, prefix + peak)
        prefix += returned
    return 1 + prefix, 1 + inner


class C4Slice3IntervalTests(unittest.TestCase):
    def test_marker_is_a_u64_and_absent_means_historical(self):
        self.assertIsNone(oracle.c4_slice3_scan_window({}))
        for depth in (0, 1, 71, 2**64 - 1):
            self.assertEqual(
                oracle.c4_slice3_scan_window({"scan_max_depth": depth}), depth + 2
            )
        for bad in (-1, 2**64, 1.5, "3", True, None):
            with self.assertRaises(ValueError):
                oracle.c4_slice3_scan_window({"scan_max_depth": bad})

    def test_window_enters_shadow_every_a_workspace_and_b(self):
        old = oracle.evaluate_input(record())
        # The historical shadow equation, from its reported operands.
        self.assertEqual(
            old["shadow.peak"], 1 + old["shadow.returned"] + old["shadow.workspace"]
        )
        for depth in (0, 3, 70):
            new = oracle.evaluate_input(record(depth))
            window = depth + 2
            self.assertEqual(
                new["shadow.peak"],
                1 + new["shadow.returned"] + new["shadow.workspace"] + window,
            )
            self.assertEqual(new["shadow.returned"], old["shadow.returned"])
            for prefix in A_PREFIXES:
                # No transport rows: the raw workspace is the old sum plus the window.
                self.assertEqual(new[f"{prefix}.W_raw"], old[f"{prefix}.W_raw"] + window)
                self.assertEqual(
                    new[f"{prefix}.native.returned"], old[f"{prefix}.native.returned"]
                )
            # Baseline profile: no entry workspace, so B's first operand decides.
            self.assertEqual(new["b.peak"], old["b.peak"] + window)
            self.assertEqual(new["b.returned"], old["b.returned"])

    def test_scan_totals_record_is_resident_only_with_the_marker(self):
        for profile in (oracle.PROFILE_BASELINE, oracle.PROFILE_ENTRY):
            current = record()
            old = oracle.evaluate_input(current, profile)
            parts = (
                current["source"]["source_records"]
                + old["resident.original"]
                + old["resident.fresh"]
                + 16
                + current["fixture_ordinals"]
                + oracle.b12_retained_bound(current["source"])
            )
            self.assertEqual(old["resident.base"], parts)
            new = oracle.evaluate_input(record(5), profile)
            self.assertEqual(new["resident.base"], parts + 1)

    def test_uniqueness_index_sits_between_a_ordinary_and_b(self):
        names = [
            "source",
            "shadow",
            "a.traversal.forward.wrapped",
            "a.ordinary.forward.wrapped",
        ]
        for traversal, ordinary in ((0, 0), (5, 2), (2, 9)):
            for depth in (None, 4):
                result = oracle.evaluate_input(record(depth, traversal, ordinary))
                stages = [(result[f"{n}.returned"], result[f"{n}.peak"]) for n in names]
                if depth is not None:
                    stages.append((0, max(traversal, ordinary) + 2))
                stages += [
                    (result["b.returned"], result["b.peak"]),
                    (result["c.returned"], result["c.peak"]),
                ]
                self.assertEqual(
                    (result["frozen.returned"], result["frozen.peak"]),
                    compose(stages),
                    (traversal, ordinary, depth),
                )

    def test_entry_profile_carries_the_same_window(self):
        old = oracle.evaluate_input(record(), oracle.PROFILE_ENTRY)
        for depth in (0, 40):
            new = oracle.evaluate_input(record(depth), oracle.PROFILE_ENTRY)
            window = depth + 2
            self.assertEqual(
                new["shadow.peak"],
                1 + new["shadow.returned"] + new["shadow.workspace"] + window,
            )
            for prefix in A_PREFIXES:
                self.assertEqual(new[f"{prefix}.W_raw"], old[f"{prefix}.W_raw"] + window)
            # D's predecessor stage reads the A native and B validators, so the
            # window can only raise it.
            self.assertGreaterEqual(new["d.predecessor.peak"], old["d.predecessor.peak"])


if __name__ == "__main__":
    unittest.main()
